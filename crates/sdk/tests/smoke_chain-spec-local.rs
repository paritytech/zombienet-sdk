use configuration::NetworkConfigBuilder;
use tokio::time::Instant;
use zombienet_sdk::environment::get_spawn_fn;

#[tokio::test(flavor = "multi_thread")]
async fn ci_docker_chain_spec_build_locally() {
    let _ = tracing_subscriber::fmt::try_init();
    let config = NetworkConfigBuilder::new()
        .with_relaychain(|r| {
            r.with_chain("polkadot-local")
                .with_default_command("polkadot")
                .with_default_image("docker.io/parity/polkadot:latest")
                .with_chain_spec_command("chain-spec-generator {{chainName}}")
                .chain_spec_command_is_local(true)
                .with_validator(|n| n.with_name("alice"))
        })
        .build()
        .expect("build should work");
    let now = Instant::now();
    let spawn_fn = get_spawn_fn();
    let _network = spawn_fn(config).await.unwrap();


    let elapsed = now.elapsed();
    println!("🚀🚀🚀🚀 network deployed in {elapsed:.2?}");
}
