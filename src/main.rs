mod chord;
mod config;
mod engine;
mod rules;

use std::fs::File;
use std::io::{Read, Write};
use std::os::fd::FromRawFd;

use typio_engine_protocol::{
    read_frame, write_frame, EngineHello, EngineKind, Frame, HostHello, MessageType, Request,
    ENGINE_PROTOCOL_FD,
};

use crate::config::ComposeConfig;
use crate::engine::ComposeEngine;

fn main() {
    let mut protocol = unsafe { File::from_raw_fd(ENGINE_PROTOCOL_FD) };
    run_protocol_loop(&mut protocol);
}

fn run_protocol_loop<S: Read + Write>(stream: &mut S) {
    let hello = EngineHello {
        engine: "compose".to_string(),
        kind: EngineKind::Keyboard,
        schema: ComposeConfig::schema(),
    };
    if write_frame(
        stream,
        &Frame::new(MessageType::EngineHello, 0, hello.encode()),
    )
    .is_err()
    {
        return;
    }

    let Ok(host_frame) = read_frame(stream) else {
        return;
    };
    let host_hello = match HostHello::decode(&host_frame.payload) {
        Ok(host)
            if host_frame.message_type == MessageType::HostHello
                && host_frame.request_id == 0
                && host.engine == hello.engine
                && host.kind == hello.kind =>
        {
            host
        }
        _ => {
            let _ = write_frame(
                stream,
                &Frame::new(
                    MessageType::Error,
                    host_frame.request_id,
                    b"expected valid host hello".to_vec(),
                ),
            );
            return;
        }
    };

    let mut engine = ComposeEngine::new(host_hello.config_dir);

    while let Ok(frame) = read_frame(stream) {
        if frame.message_type != MessageType::Request || frame.request_id == 0 {
            let _ = write_frame(
                stream,
                &Frame::new(
                    MessageType::Error,
                    frame.request_id,
                    b"expected request".to_vec(),
                ),
            );
            continue;
        }
        let Ok(request) = Request::decode(&frame.payload) else {
            let _ = write_frame(
                stream,
                &Frame::new(
                    MessageType::Error,
                    frame.request_id,
                    b"malformed request".to_vec(),
                ),
            );
            continue;
        };
        if request == Request::Shutdown {
            break;
        }
        let reply = engine.handle_request(request);
        if write_frame(
            stream,
            &Frame::new(MessageType::Response, frame.request_id, reply.encode()),
        )
        .is_err()
        {
            break;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::net::UnixStream;
    use std::thread;
    use typio_engine_protocol::{Availability, Reply, ReplyRecord};

    #[test]
    fn protocol_loop_handshake_initialize_and_shutdown() {
        let (mut host, mut worker) = UnixStream::pair().unwrap();
        let handle = thread::spawn(move || run_protocol_loop(&mut worker));

        let hello_frame = read_frame(&mut host).unwrap();
        assert_eq!(hello_frame.message_type, MessageType::EngineHello);
        let engine_hello = EngineHello::decode(&hello_frame.payload).unwrap();
        assert_eq!(engine_hello.engine, "compose");
        assert_eq!(engine_hello.kind, EngineKind::Keyboard);
        assert_eq!(engine_hello.schema.len(), 1);
        assert_eq!(engine_hello.schema[0].key, "engines.compose.trigger");

        let host_hello = HostHello {
            engine: "compose".to_string(),
            kind: EngineKind::Keyboard,
            config_dir: String::new(),
            data_dir: String::new(),
            state_dir: String::new(),
        };
        write_frame(
            &mut host,
            &Frame::new(MessageType::HostHello, 0, host_hello.encode()),
        )
        .unwrap();

        write_frame(
            &mut host,
            &Frame::new(MessageType::Request, 1, Request::Initialize.encode()),
        )
        .unwrap();
        let init_resp = read_frame(&mut host).unwrap();
        let init_reply = Reply::decode(&init_resp.payload).unwrap();
        assert!(matches!(init_reply.records[0], ReplyRecord::Ok));

        write_frame(
            &mut host,
            &Frame::new(MessageType::Request, 2, Request::Availability.encode()),
        )
        .unwrap();
        let avail_resp = read_frame(&mut host).unwrap();
        let avail_reply = Reply::decode(&avail_resp.payload).unwrap();
        assert!(matches!(
            avail_reply.records[0],
            ReplyRecord::Availability(Availability::Ready)
        ));

        write_frame(
            &mut host,
            &Frame::new(MessageType::Request, 3, Request::Shutdown.encode()),
        )
        .unwrap();
        handle.join().unwrap();
    }
}
