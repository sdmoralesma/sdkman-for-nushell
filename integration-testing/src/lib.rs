extern crate tracing;

pub mod docker_manager {

    use anyhow::{Context, Result, bail};
    use rexpect::session::PtySession;
    use rexpect::spawn;

    use std::process::Command;

    /// Run a docker command and return the trimmed stdout as String.
    /// The `command` slice should contain the docker arguments (e.g. `["ps", "-a"]`).
    pub fn exec_docker_cmd(command: &[&str]) -> Result<String> {
        tracing::debug!("Running docker {:?}", command);

        let output = Command::new("docker")
            .args(command)
            .output()
            .with_context(|| format!("failed to execute docker command: {:?}", command))?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(anyhow::anyhow!(
                "docker command {:?} failed (status: {}): {}",
                command,
                output.status,
                stderr
            ));
        }

        let stdout = String::from_utf8_lossy(&output.stdout).to_string();
        tracing::info!("docker raw output: {}", stdout);
        Ok(stdout.trim().to_string())
    }

    /// Run an SDKMAN command inside the specified container and return its output.
    pub fn exec_sdkman_cmd_in_container(container_id: &str, command: &str) -> Result<String> {
        let full_cmd = format!(
            "source /home/tester/.sdkman/bin/sdkman-init.sh && {}",
            command
        );

        let args_vec = [
            "exec".to_string(),
            container_id.to_string(),
            "bash".to_string(),
            "-c".to_string(),
            full_cmd,
        ];
        let args_ref: Vec<&str> = args_vec.iter().map(|s| s.as_str()).collect();

        exec_docker_cmd(&args_ref)
    }

    pub fn start_container() -> Result<String> {
        tracing::info!("Starting Docker container for integration tests");

        // Run the container and propagate any errors from exec_docker_cmd with additional context
        let raw = exec_docker_cmd(&[
            "run",
            "-d",
            "sdkman-nushell-it:latest",
            "bash",
            "-c",
            "while true; do sleep 1; done",
        ])
        .with_context(|| "failed to start docker container")?;

        // Normalize: trim whitespace and strip surrounding single quotes (docker inspect may include them)
        let raw = raw.trim().trim_matches('\'').to_string();

        // Extract the first token from the output as the container id.
        // `docker run -d` typically returns just the container id, but be defensive in case of extra output.
        let container_id = raw
            .split_whitespace()
            .next()
            .map(|s| s.to_string())
            .unwrap_or_default();

        // Validate result and include raw output for easier debugging
        if container_id.is_empty() {
            bail!(
                "docker run returned empty container id (raw output: {})",
                raw
            );
        }

        tracing::info!(container_id = %container_id, "Started Docker container");
        Ok(container_id)
    }

    pub fn stop_container(container: &str) -> Result<String> { 
        exec_docker_cmd(&["stop", container])
    }
    
    pub fn status_container(container: &str) -> Result<String> {
        exec_docker_cmd(&["inspect", "-f", "'{{.State.Status}}'", container])
    }

    /// Run an _interactive_ SDKMAN command inside the specified container and return its output.
    pub fn exec_sdkman_version(container: &str) -> Result<()> {
        // Launch interactive bash inside container
        let mut p = create_session(container);

        // Load SDKMAN
        p.send_line("source /home/tester/.sdkman/bin/sdkman-init.sh")?;
        p.send_line("echo SDKMAN_READY")?;
        p.exp_regex("SDKMAN_READY")?;

        // Assert the version command works
        p.send_line("sdk version")?;
        let sdkman_ver_regex = r"native: 0\.7\.14 \(linux aarch64\)";
        let (unread, matched) = p.exp_regex(sdkman_ver_regex)?;

        p.send_line("exit")?;
        p.exp_eof()?;
        tracing::info!("UNREAD: {}, MATCHED: {}", unread, matched);
        Ok(())
    }

    /// Run an _interactive_ SDKMAN command inside the specified container and return its output.
    pub fn exec_sdkman_completions(container: &str) -> Result<String> {
        // Launch interactive bash inside container
        let mut p = create_session(container);

        // Load SDKMAN
        p.send_line("source /home/tester/.sdkman/bin/sdkman-init.sh")?;
        p.send_line("echo SDKMAN_READY")?;
        p.exp_regex("SDKMAN_READY")?;

        // Send the sdk prefix
        p.send("sdk ")?;
        p.send("\t")?; // Send TAB
        p.send("\t")?; // Send TAB
        p.flush()?;

        // Assert the completions worked
        let output =
            p.exp_string(r"config      env         home        offline     update      version")?;
        tracing::info!("OUTPUT: {}", output);
        p.send_control('c')?;
        p.send_line("exit")?;
        p.exp_regex(r"\$ ")?;
        Ok(output)
    }

    fn create_session(container: &str) -> PtySession {
        let cmd = &format!("docker exec -it {} bash --noprofile --norc -i", container);
        spawn(cmd, Some(5_000)).expect("Cannot create docker session")
    }

    fn create_nushell_session(container: &str) -> PtySession {
        let cmd = &format!("docker exec -it {} nu -i", container);
        spawn(cmd, Some(10_000)).expect("Cannot create nushell session")
    }

    /// Test Nushell completions for sdk command
    pub fn exec_nushell_sdk_completions(container: &str) -> Result<String> {
        let mut p = create_nushell_session(container);

        // Load the overlay
        p.send_line("overlay use /home/tester/.config/nushell/overlays/sdkman.nu")?;
        p.exp_regex(r">")?;

        // Type sdk and press TAB for completions
        p.send("sdk ")?;
        p.send("\t")?;
        p.flush()?;

        // Look for completion suggestions (subcommands like install, list, etc.)
        let (_, output) = p.exp_regex(r"(install|list|version|help)")?;
        tracing::info!("Nushell completions output: {}", output);

        p.send_control('c')?;
        p.send_line("exit")?;
        p.exp_eof()?;

        Ok(output)
    }
}
