#[tokio::test]
async fn send_batch_request() {
    let runtime = basic_runtime();

    let dummy = runtime
        .load_plugin("Dummy")
        .await
        .expect("Plugin not found inside the Plugins Folder");

    let mut params = serde_json!({
        [
            {"name": "bob"},
            {"name": "michael"},
            {"name": "rafael"},
        ]
    });

    let mut counter = 0;
    let requests: Vec<RpcRequest> = params
        .iter()
        .map(|param| {
            counter += 1;
            RpcRequest("Say Hi", param, Some(RpcId(counter)))
        })
        .collect();

    let responses = dummy
        .run(requests)
        .await
        .expect("Plugin failed to do its job");

    let payloads = responses.get_payload();

    for payload in payloads {
        println!(payload);
    }
}

#[tokio::test]
async fn sending_action() {
    let runtime = basic_runtime();

    let dummy = runtime
        .load_plugin("Dummy")
        .await
        .expect("Plugin not found inside the Plugins Folder");

    let mut params = serde_json!({"name": "bob"});

    let request = RpcRequest("Say Hi", Some(params), Some(RpcId(1)));

    let payload = dummy
        .run(request)
        .await
        .expect("Plugin failed to do its job")
        .get_payload();

    println!(payload);
}

#[tokio::test]
async fn plugin_cycle() {
    let runtime = basic_runtime();

    let plugin_handle = runtime.load("Dummy").expect("Plugin not found");

    plugin_handle.stop();
}
