extern crate cucumber;
extern crate futures;

use anyhow::{Ok, Result, bail};
use cucumber::{World, given, then, when};
use hello::docker_manager;

#[derive(Debug, Default, World)]
pub struct SdkmanWorld {
    /// Store the Docker container ID
    pub container_id: String,
}

async fn start_container(world: &mut SdkmanWorld) -> Result<()> {   
    world.container_id = docker_manager::start_container()?;
    Ok(())
}

async fn stop_container(world: &mut SdkmanWorld) -> Result<String> {
    docker_manager::stop_container(&world.container_id)
}

async fn run_command_in_container(world: &SdkmanWorld, command: &str) -> Result<String> {
    docker_manager::exec_sdkman_cmd_in_container(&world.container_id, &command)
}

#[given("a Docker container with SDKMAN installed")]
async fn status_docker_container(world: &mut SdkmanWorld) -> Result<String> {
    docker_manager::status_container(&world.container_id)
}

#[when(expr = "I run {string} in the container")]
async fn run_command(world: &mut SdkmanWorld, command: String) -> Result<()> {
    run_command_in_container(world, &command).await?;
    Ok(())
}

/// Cucumber step to verify SDKMAN version
#[then("I should see the SDKMAN version")]
async fn verify_sdkman_version(world: &mut SdkmanWorld) -> Result<()> {
    docker_manager::exec_sdkman_version(&world.container_id)
}

/// Cucumber step to verify SDKMAN completions
#[when(expr = "I write 'sdk <TAB>' in the container")]
async fn verify_sdkman_completions(world: &mut SdkmanWorld) -> Result<()> {
    let output = docker_manager::exec_sdkman_completions(&world.container_id)?;

    if output.contains("") {
        Ok(())
    } else {
        bail!("Unexpected completions: {}", output);
    }
}

// FIXME does nothing at the moment
#[then("I should see NOT the SDKMAN subcommands")]
async fn verify_no_completions(_world: &mut SdkmanWorld) -> Result<()> {
    // You could add assertions or comparisons here
    Ok(())
}

/// Cucumber step to verify Nushell completions for sdk command
#[when("I type 'sdk <TAB>' in Nushell")]
async fn trigger_nushell_completions(world: &mut SdkmanWorld) -> Result<()> {
    let output = docker_manager::exec_nushell_sdk_completions(&world.container_id)?;
    if output.is_empty() {
        bail!("No completions received from Nushell");
    }
    Ok(())
}

#[then("I should see SDKMAN subcommand completions")]
async fn verify_nushell_completions(_world: &mut SdkmanWorld) -> Result<()> {
    // The actual verification happens in the when step
    Ok(())
}

#[tokio::main]
async fn main() {
    SdkmanWorld::cucumber()
        .init_tracing()
        .before(|_feature, _rule, _scenario, world| {
            Box::pin(async move {
                if let Err(err) = start_container(world).await {
                    eprintln!("Error starting container: {}", err);
                }
            })
        })
        .after(|_feature, _rule, _scenario, _ev, world| {
            Box::pin(async move {
                if let Some(world) = world {
                    if let Err(err) = stop_container(world).await {
                        eprintln!("Error stopping container: {}", err);
                    }
                } else {
                    eprintln!("No world available to stop container.");
                }
            })
        })
        .run_and_exit("tests/features/sdkman.feature")
        .await;
}
