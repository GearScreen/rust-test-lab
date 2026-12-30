use core::time::Duration;
use iceoryx2::prelude::*;
use rust_test_lab::TestEnum;
use std::error::Error;

// IPC Client = Instance

const CYCLE_TIME: Duration = Duration::from_secs(1);

fn main() {
    let _ = run_ipc_client_request();
}

/// Request-Response
fn run_ipc_client_request() -> Result<(), Box<dyn Error>> {
    let node = NodeBuilder::new().create::<ipc::Service>()?;

    let service = node
        .service_builder(&"My/Funk/ServiceName".try_into()?)
        .request_response::<TestEnum, TestEnum>()
        .open_or_create()?;

    let client = service.client_builder().create()?;

    // sending first request by using slower, inefficient copy API
    // let mut pending_response = client.send_copy(1234)?;

    let t = TestEnum::Test1;
    let mut pending_response = client.send_copy(t)?;

    while node.wait(CYCLE_TIME).is_ok() {
        // acquire all responses to our request from our buffer that were sent by the servers
        while let Some(response) = pending_response.receive()? {
            println!("  received response: {:?}", *response);
        }

        // send all other requests by using zero copy API
        let request = client.loan_uninit()?;
        // let request = request.write_payload(5678);

        let t = TestEnum::Test1;
        let request = request.write_payload(t);

        pending_response = request.send()?;
    }

    return Ok(());
}
