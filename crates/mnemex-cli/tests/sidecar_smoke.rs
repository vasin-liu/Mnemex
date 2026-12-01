#![cfg(windows)]

use std::{env, io, net::TcpListener, process::Command};

#[test]
fn preserves_an_existing_listener() -> io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let file = env::current_exe()?;
    let output = Command::new(env!("CARGO_BIN_EXE_sidecar-smoke"))
        .arg(&file)
        .arg(&file)
        .arg(listener.local_addr()?.port().to_string())
        .output()?;
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("is occupied"));
    std::net::TcpStream::connect(listener.local_addr()?)?;
    Ok(())
}

#[test]
#[ignore = "requires explicitly supplied llama-server and GGUF"]
fn generates_with_real_llama_server() -> io::Result<()> {
    let input = |key| env::var_os(key).ok_or_else(|| io::Error::other(format!("missing {key}")));
    let port = TcpListener::bind("127.0.0.1:0")?.local_addr()?.port();
    let output = Command::new(env!("CARGO_BIN_EXE_sidecar-smoke"))
        .arg(input("MNEMEX_LLAMA_SERVER")?)
        .arg(input("MNEMEX_LLAMA_MODEL")?)
        .arg(port.to_string())
        .output()?;
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(!String::from_utf8_lossy(&output.stdout).trim().is_empty());
    TcpListener::bind(("127.0.0.1", port))?;
    Ok(())
}
