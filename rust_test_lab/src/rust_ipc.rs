use core::time::Duration;
use std::error::Error;
use iceoryx2::prelude::*;

// IPC Server

const CYCLE_TIME: Duration = Duration::from_millis(100);

/// Request-Response
pub fn run_icp_server_req() -> Result<(), Box<dyn Error>> {
    let node = NodeBuilder::new().create::<ipc::Service>()?;

    let service = node
        .service_builder(&"My/Funk/ServiceName".try_into()?)
        .request_response::<u64, u64>()
        .open_or_create()?;

    let server = service.server_builder().create()?;

    while node.wait(CYCLE_TIME).is_ok() {
        while let Some(active_request) = server.receive()? {
            println!("received request: {:?}", *active_request);

            // use zero copy API, send out some responses to demonstrate the streaming API
            for n in 0..4 {
                let response = active_request.loan_uninit()?;
                let response = response.write_payload(n as _);
                println!("  send response: {:?}", *response);
                response.send()?;
            }
        }
    }

    return Ok(());
}
