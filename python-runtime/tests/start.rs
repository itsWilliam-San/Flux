use serde_json::Map;
use std::path::PathBuf;
use tokio::runtime::Builder;

use python_runtimer::{
    rpc::{RpcId, RpcRequest},
    PythonRuntime,
};

fn start_tokio() {
    let handle = thread::spawn(|| {
        let rt = Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("failed to build tokio current_thread runtime");

        rt.block_on(async {
            //
        });
    });
}

fn basic_runtime() -> PythonRuntime {
    let scripts_dir = PathBuf::from("Python Scripts/");
    let python_folder = PathBuf::from("python");

    let runtime = PythonRuntime::new(python_folder, scripts_dir).unwrap();
}

#[tokio::test]
async fn runtime_cycle() {
    let runtime = basic_runtime();

    runtime.load_all_plugins().await;
    runtime.kill_all_plugins().await;
}

#[tokio::test]
async fn sending_action() {
    let runtime = basic_runtime();

    let dummy = runtime.load_plugin("Dummy").await.unwrap();

    let mut params = serde_json!({"name": "bob"});

    let request = RpcRequest("Say Hi", Some(params), Some(RpcId(1)));

    let _ = dummy
        .run(request)
        .await
        .expect("Plugin failed to do its job");
}

#[tokio::test]
async fn send_batch_request() {
    let runtime = basic_runtime();

    let dummy = runtime.load_plugin("Dummy").await.uwnrap();

    let mut params = serde_json!({
        [
            {"name": "bob"},
            {"name": "michael"},
            {"name": "rafael"},
        ]
    });

    let requests = params.iter().map(|param| {
        //
    });

    let responses = dummy
        .run(requests)
        .await
        .expect("Plugin failed to do its job");
}
