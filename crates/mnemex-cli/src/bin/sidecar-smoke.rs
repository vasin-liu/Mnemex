#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_only_nonzero_ports() {
        assert_eq!(parse_port("8172").ok(), Some(8172));
        for invalid in ["0", "65536", "localhost:8172"] {
            assert!(parse_port(invalid).is_err());
        }
    }

    #[test]
    fn rejects_nonlocal_and_device_paths() {
        for invalid in [
            r"\\server\share\model.gguf",
            r"\\.\pipe\model",
            "https://example.com/model",
        ] {
            assert!(local_file(invalid.as_ref()).is_err());
        }
    }

    #[test]
    fn requires_exact_address_and_owner() {
        let rows = " TCP  127.0.0.1:8172  0.0.0.0:0  LISTENING  42\n TCP  127.0.0.1:8173  127.0.0.1:80  ESTABLISHED  42";
        assert_eq!(listener_owner(rows, "127.0.0.1:8172"), Some(42));
        assert_eq!(listener_owner(rows, "127.0.0.1:8173"), None);
        assert_eq!(listener_owner(rows, "127.0.0.1:817"), None);
    }
}
#[cfg(windows)]
#[path = "../sidecar/windows.rs"]
mod windows;

#[cfg(any(windows, test))]
use std::{
    io,
    path::{Path, PathBuf},
};

#[cfg(any(windows, test))]
fn parse_port(value: &str) -> io::Result<u16> {
    value
        .parse::<std::num::NonZeroU16>()
        .map(|port| port.get())
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "expected a port in 1..=65535"))
}

#[cfg(any(windows, test))]
fn local_file(path: &Path) -> io::Result<PathBuf> {
    use std::path::{Component, Prefix};
    fn is_local(path: &Path) -> bool {
        match path.components().next() {
            Some(Component::Prefix(prefix)) => {
                matches!(prefix.kind(), Prefix::Disk(_) | Prefix::VerbatimDisk(_))
            }
            _ => !path.to_string_lossy().contains("://"),
        }
    }
    if is_local(path) {
        let absolute = path.canonicalize()?;
        if is_local(&absolute) && absolute.is_file() {
            return Ok(absolute);
        }
    }
    Err(io::Error::new(
        io::ErrorKind::InvalidInput,
        "expected a local file",
    ))
}

#[cfg(any(windows, test))]
fn listener_owner(rows: &str, address: &str) -> Option<u32> {
    rows.lines().find_map(|line| {
        let mut fields = line.split_whitespace();
        if fields.next()? != "TCP" || fields.next()? != address || fields.next()? != "0.0.0.0:0" {
            return None;
        }
        fields.next()?;
        fields.next()?.parse().ok()
    })
}

#[cfg(not(windows))]
fn main() -> std::process::ExitCode {
    eprintln!("sidecar-smoke requires Windows");
    std::process::ExitCode::FAILURE
}

#[cfg(windows)]
fn main() -> std::process::ExitCode {
    match run() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("sidecar smoke failed: {error}");
            std::process::ExitCode::FAILURE
        }
    }
}

#[cfg(windows)]
fn run() -> io::Result<()> {
    use std::{env, net::TcpListener, time::Duration};

    let invalid = || {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "usage: sidecar-smoke <llama-server.exe> <model.gguf> <port>",
        )
    };
    let mut args = env::args_os().skip(1);
    let server = local_file(Path::new(&args.next().ok_or_else(invalid)?))?;
    let model = local_file(Path::new(&args.next().ok_or_else(invalid)?))?;
    let port = args.next().ok_or_else(invalid)?;
    let port = parse_port(port.to_str().ok_or_else(invalid)?)?;
    if args.next().is_some() {
        return Err(invalid());
    }
    let address = format!("127.0.0.1:{port}");
    let conflict = || io::Error::new(io::ErrorKind::AddrInUse, format!("port {port} is occupied"));
    drop(TcpListener::bind(&address).map_err(|error| {
        if error.kind() == io::ErrorKind::AddrInUse {
            conflict()
        } else {
            error
        }
    })?);
    let child = windows::Child::start(&server, &model, port)?;
    wait_for_listener(&child, port, Duration::from_secs(120))?;
    generate(port)?;
    if child.exited()? {
        return Err(io::Error::other("llama-server exited during inference"));
    }
    child.stop()
}

#[cfg(windows)]
fn wait_for_listener(
    child: &windows::Child,
    port: u16,
    timeout: std::time::Duration,
) -> io::Result<()> {
    use std::{
        process::Command,
        time::{Duration, Instant},
    };
    let address = format!("127.0.0.1:{port}");
    let wildcard = format!("0.0.0.0:{port}");
    let deadline = Instant::now() + timeout;
    let netstat = windows::system_tool("netstat.exe")?;
    loop {
        let listing = Command::new(&netstat)
            .args(["-ano", "-p", "TCP"])
            .output()?;
        if !listing.status.success() {
            return Err(io::Error::other("netstat failed"));
        }
        let rows = String::from_utf8_lossy(&listing.stdout);
        let owner = listener_owner(&rows, &address);
        if owner.is_some_and(|pid| pid != child.pid()) || listener_owner(&rows, &wildcard).is_some()
        {
            return Err(io::Error::new(
                io::ErrorKind::AddrInUse,
                format!("port {port} is occupied"),
            ));
        }
        if child.exited()? {
            return Err(io::Error::other(format!(
                "llama-server exited during startup with code {}",
                child.exit_code()?
            )));
        }
        if owner == Some(child.pid()) {
            return Ok(());
        }
        if Instant::now() >= deadline {
            return Err(io::Error::new(
                io::ErrorKind::TimedOut,
                "llama-server startup timed out",
            ));
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

#[cfg(windows)]
fn generate(port: u16) -> io::Result<()> {
    use std::process::Command;
    // Connect directly and parse JSON using Windows PowerShell's built-in facilities.
    let script = r#"
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Net.Http
$handler = [System.Net.Http.HttpClientHandler]::new()
$handler.UseProxy = $false
$handler.AllowAutoRedirect = $false
$client = [System.Net.Http.HttpClient]::new($handler, $false)
$client.Timeout = [TimeSpan]::FromSeconds(5)
$base = 'http://127.0.0.1:' + $env:MNEMEX_SMOKE_PORT
try {
    $deadline = [DateTime]::UtcNow.AddSeconds(120)
    do {
        $health = $client.GetAsync($base + '/health').GetAwaiter().GetResult()
        $ready = $health.IsSuccessStatusCode
        $health.Dispose()
        if (!$ready) { Start-Sleep -Milliseconds 250 }
    } until ($ready -or [DateTime]::UtcNow -ge $deadline)
    if (!$ready) { throw 'llama-server health check timed out' }
} finally {
    $client.Dispose()
}
$request = [System.Net.Http.StringContent]::new(
    '{"messages":[{"role":"user","content":"Reply with one word: hello"}],"max_tokens":32,"temperature":0,"stream":false}',
    [Text.Encoding]::UTF8, 'application/json')
$client = [System.Net.Http.HttpClient]::new($handler)
$client.Timeout = [TimeSpan]::FromSeconds(30)
try {
    $result = $client.PostAsync($base + '/v1/chat/completions', $request).GetAwaiter().GetResult()
    [void]$result.EnsureSuccessStatusCode()
    $body = $result.Content.ReadAsStringAsync().GetAwaiter().GetResult() | ConvertFrom-Json
    if ([string]::IsNullOrWhiteSpace($body.choices[0].message.content)) { throw 'empty generation' }
    Write-Output $body.choices[0].message.content
} finally {
    $client.Dispose()
    $handler.Dispose()
}
"#;
    let status = Command::new(windows::system_tool(
        "WindowsPowerShell/v1.0/powershell.exe",
    )?)
    .args(["-NoProfile", "-NonInteractive", "-Command", script])
    .env("MNEMEX_SMOKE_PORT", port.to_string())
    .status()?;
    if !status.success() {
        return Err(io::Error::other("llama-server inference smoke failed"));
    }
    Ok(())
}
