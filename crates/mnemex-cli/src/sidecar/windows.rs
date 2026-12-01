//! Windows process ownership boundary, registered in ADR-014.
#![allow(unsafe_code)]

use std::{
    ffi::c_void,
    io,
    mem::{size_of, zeroed},
    os::windows::{
        ffi::OsStrExt,
        io::{AsRawHandle, FromRawHandle, OwnedHandle},
    },
    path::{Path, PathBuf},
    ptr::null_mut,
};

type Handle = *mut c_void;

#[repr(C)]
struct BasicLimits {
    process_time: i64,
    job_time: i64,
    flags: u32,
    min_working_set: usize,
    max_working_set: usize,
    active_limit: u32,
    affinity: usize,
    priority: u32,
    scheduling: u32,
}

#[repr(C)]
struct ExtendedLimits {
    basic: BasicLimits,
    io_counters: [u64; 6],
    memory_limits: [usize; 4],
}

#[repr(C)]
struct StartupInfo {
    size: u32,
    reserved: *mut u16,
    desktop: *mut u16,
    title: *mut u16,
    dimensions: [u32; 7],
    flags: u32,
    show: u16,
    reserved_size: u16,
    reserved_data: *mut u8,
    std_handles: [Handle; 3],
}

#[repr(C)]
struct StartupInfoEx {
    startup: StartupInfo,
    attributes: *mut c_void,
}

#[repr(C)]
struct ProcessInformation {
    process: Handle,
    thread: Handle,
    pid: u32,
    tid: u32,
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn CreateJobObjectW(attributes: *mut c_void, name: *const u16) -> Handle;
    fn SetInformationJobObject(job: Handle, class: i32, info: *const c_void, length: u32) -> i32;
    fn InitializeProcThreadAttributeList(
        list: *mut c_void,
        count: u32,
        flags: u32,
        size: *mut usize,
    ) -> i32;
    fn UpdateProcThreadAttribute(
        list: *mut c_void,
        flags: u32,
        attribute: usize,
        value: *const c_void,
        size: usize,
        previous: *mut c_void,
        returned: *mut usize,
    ) -> i32;
    fn DeleteProcThreadAttributeList(list: *mut c_void);
    fn CreateProcessW(
        application: *const u16,
        command: *mut u16,
        process_attributes: *mut c_void,
        thread_attributes: *mut c_void,
        inherit: i32,
        flags: u32,
        environment: *mut c_void,
        directory: *const u16,
        startup: *const StartupInfo,
        info: *mut ProcessInformation,
    ) -> i32;
    fn WaitForSingleObject(handle: Handle, milliseconds: u32) -> u32;
    fn GetExitCodeProcess(process: Handle, code: *mut u32) -> i32;
    #[cfg(test)]
    fn OpenProcess(access: u32, inherit: i32, pid: u32) -> Handle;
    fn GetSystemDirectoryW(buffer: *mut u16, size: u32) -> u32;
}

struct Attributes(Vec<usize>);

impl Attributes {
    fn ptr(&mut self) -> *mut c_void {
        self.0.as_mut_ptr().cast()
    }

    fn new() -> io::Result<Self> {
        let mut size = 0;
        // The initial call queries the required storage size.
        unsafe { InitializeProcThreadAttributeList(null_mut(), 1, 0, &mut size) };
        if size == 0 {
            return Err(io::Error::last_os_error());
        }
        let mut storage = vec![0usize; size.div_ceil(size_of::<usize>())];
        // Storage is aligned and owned for the lifetime of the list.
        check(unsafe {
            InitializeProcThreadAttributeList(storage.as_mut_ptr().cast(), 1, 0, &mut size)
        })?;
        Ok(Self(storage))
    }
}

impl Drop for Attributes {
    fn drop(&mut self) {
        // The list was initialized successfully and still owns its storage.
        unsafe { DeleteProcThreadAttributeList(self.ptr()) };
    }
}

pub struct Child {
    job: OwnedHandle,
    process: OwnedHandle,
    pid: u32,
}

impl Child {
    pub fn start(server: &Path, model: &Path, port: u16) -> io::Result<Self> {
        let mut arguments = Vec::new();
        arguments.extend(" --model \"".encode_utf16());
        arguments.extend(model.as_os_str().encode_wide());
        arguments.extend(
            format!("\" --host 127.0.0.1 --port {port} --ctx-size 1024 --reasoning off")
                .encode_utf16(),
        );
        Self::start_with_arguments(server, arguments)
    }

    fn start_with_arguments(server: &Path, arguments: Vec<u16>) -> io::Result<Self> {
        const KILL_ON_JOB_CLOSE: u32 = 0x2000;
        const EXTENDED_LIMIT_INFORMATION: i32 = 9;
        const JOB_LIST: usize = 0x0002_000d;
        const EXTENDED_STARTUPINFO_PRESENT: u32 = 0x0008_0000;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        // Null security attributes give the unnamed job a noninheritable handle.
        let job = unsafe { CreateJobObjectW(null_mut(), std::ptr::null()) };
        if job.is_null() {
            return Err(io::Error::last_os_error());
        }
        let job = unsafe { OwnedHandle::from_raw_handle(job) };
        // This C structure consists entirely of integers.
        let mut limits: ExtendedLimits = unsafe { zeroed() };
        limits.basic.flags = KILL_ON_JOB_CLOSE;
        check(unsafe {
            SetInformationJobObject(
                job.as_raw_handle(),
                EXTENDED_LIMIT_INFORMATION,
                (&raw const limits).cast(),
                size_of::<ExtendedLimits>() as u32,
            )
        })?;
        let job_handle = job.as_raw_handle();
        let mut attributes = Attributes::new()?;
        // The job handle and its address remain valid until after the list is deleted.
        check(unsafe {
            UpdateProcThreadAttribute(
                attributes.ptr(),
                0,
                JOB_LIST,
                (&raw const job_handle).cast(),
                size_of::<Handle>(),
                null_mut(),
                null_mut(),
            )
        })?;

        let application: Vec<_> = server.as_os_str().encode_wide().chain([0]).collect();
        // Canonical file paths contain neither quotes nor a trailing separator.
        let mut command = vec![u16::from(b'"')];
        command.extend(server.as_os_str().encode_wide());
        command.push(u16::from(b'"'));
        command.extend(arguments);
        command.push(0);
        // These C output/input structures permit zero initialization.
        let mut startup: StartupInfoEx = unsafe { zeroed() };
        startup.startup.size = size_of::<StartupInfoEx>() as u32;
        startup.attributes = attributes.ptr();
        let mut info: ProcessInformation = unsafe { zeroed() };
        // CreateProcessW receives a writable terminated command and initialized attribute list.
        check(unsafe {
            CreateProcessW(
                application.as_ptr(),
                command.as_mut_ptr(),
                null_mut(),
                null_mut(),
                0,
                EXTENDED_STARTUPINFO_PRESENT | CREATE_NO_WINDOW,
                null_mut(),
                std::ptr::null(),
                &startup.startup,
                &mut info,
            )
        })?;
        // A successful call transfers ownership of both handles.
        let process = unsafe { OwnedHandle::from_raw_handle(info.process) };
        drop(unsafe { OwnedHandle::from_raw_handle(info.thread) });
        Ok(Self {
            job,
            process,
            pid: info.pid,
        })
    }

    pub fn pid(&self) -> u32 {
        self.pid
    }

    pub fn exited(&self) -> io::Result<bool> {
        wait(&self.process, 0)
    }

    pub fn exit_code(&self) -> io::Result<u32> {
        let mut code = 0;
        // The process handle is owned and the output points to writable storage.
        check(unsafe { GetExitCodeProcess(self.process.as_raw_handle(), &mut code) })?;
        Ok(code)
    }

    pub fn stop(self) -> io::Result<()> {
        drop(self.job);
        if wait(&self.process, 5000)? {
            Ok(())
        } else {
            Err(io::Error::new(
                io::ErrorKind::TimedOut,
                "sidecar did not exit",
            ))
        }
    }
}

fn check(status: i32) -> io::Result<()> {
    if status == 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(())
    }
}

fn wait(handle: &OwnedHandle, milliseconds: u32) -> io::Result<bool> {
    // The handle remains valid throughout the call.
    match unsafe { WaitForSingleObject(handle.as_raw_handle(), milliseconds) } {
        0 => Ok(true),
        258 => Ok(false),
        _ => Err(io::Error::last_os_error()),
    }
}

pub fn system_tool(relative: &str) -> io::Result<PathBuf> {
    use std::os::windows::ffi::OsStringExt;
    let mut buffer = [0u16; 32768];
    // The buffer is writable for the full stated capacity.
    let size = unsafe { GetSystemDirectoryW(buffer.as_mut_ptr(), buffer.len() as u32) } as usize;
    if size == 0 || size >= buffer.len() {
        return Err(io::Error::last_os_error());
    }
    Ok(PathBuf::from(std::ffi::OsString::from_wide(&buffer[..size])).join(relative))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        io::BufRead,
        net::TcpListener,
        process::{Command, Stdio},
        time::Duration,
    };

    #[test]
    fn listener_timeout_and_late_conflict() -> io::Result<()> {
        let program = system_tool("WindowsPowerShell/v1.0/powershell.exe")?;
        let arguments = " -NoProfile -NonInteractive -Command Start-Sleep -Seconds 60"
            .encode_utf16()
            .collect();
        let child = Child::start_with_arguments(&program, arguments)?;
        let listener = TcpListener::bind("127.0.0.1:0")?;
        let port = listener.local_addr()?.port();
        let conflict = super::super::wait_for_listener(&child, port, Duration::ZERO);
        assert!(matches!(conflict, Err(error) if error.kind() == io::ErrorKind::AddrInUse));
        std::net::TcpStream::connect(listener.local_addr()?)?;
        drop(listener);
        let timeout = super::super::wait_for_listener(&child, port, Duration::ZERO);
        assert!(matches!(timeout, Err(error) if error.kind() == io::ErrorKind::TimedOut));
        child.stop()
    }

    #[test]
    fn forced_host_exit_closes_job() -> io::Result<()> {
        force_host_exit(false)?;
        force_host_exit(true)
    }

    fn force_host_exit(before_listening: bool) -> io::Result<()> {
        let mut host = Command::new(std::env::current_exe()?)
            .args([
                "--ignored",
                "--exact",
                "windows::tests::job_host",
                "--nocapture",
            ])
            .env(
                "MNEMEX_TEST_KILL_BEFORE_LISTENING",
                if before_listening { "1" } else { "0" },
            )
            .stdout(Stdio::piped())
            .spawn()?;
        let stdout = host
            .stdout
            .take()
            .ok_or_else(|| io::Error::other("missing host stdout"))?;
        let (send, receive) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            for line in io::BufReader::new(stdout).lines().map_while(Result::ok) {
                if let Some(details) = line.strip_prefix("SIDECAR_STARTED=") {
                    let _ = send.send(details.to_owned());
                    break;
                }
            }
        });
        let started = receive.recv_timeout(std::time::Duration::from_secs(15));
        let observed = started.map_err(io::Error::other).and_then(|details| {
            let (pid, address) = details
                .split_once(' ')
                .ok_or_else(|| io::Error::other("invalid fixture event"))?;
            let pid = pid.parse().map_err(io::Error::other)?;
            // The fixture reports a live process; retain a synchronization handle
            // across the host's forced exit.
            let handle = unsafe { OpenProcess(0x0010_0000, 0, pid) };
            if handle.is_null() {
                return Err(io::Error::last_os_error());
            }
            Ok((
                unsafe { OwnedHandle::from_raw_handle(handle) },
                address.to_owned(),
            ))
        });
        let termination = host.kill();
        host.wait()?;
        termination?;
        let (process, address) = observed?;
        assert!(wait(&process, 5000)?, "sidecar survived host termination");
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        loop {
            if std::net::TcpListener::bind(&address).is_ok() {
                return Ok(());
            }
            if std::time::Instant::now() >= deadline {
                return Err(io::Error::other(
                    "sidecar listener survived host termination",
                ));
            }
            std::thread::sleep(std::time::Duration::from_millis(25));
        }
    }

    #[test]
    #[ignore = "subprocess fixture"]
    fn job_host() -> io::Result<()> {
        let program = system_tool("WindowsPowerShell/v1.0/powershell.exe")?;
        let socket = std::net::TcpListener::bind("127.0.0.1:0")?;
        let address = socket.local_addr()?;
        drop(socket);
        let before_listening =
            std::env::var("MNEMEX_TEST_KILL_BEFORE_LISTENING").as_deref() == Ok("1");
        let command = if before_listening {
            "Start-Sleep -Seconds 30".to_owned()
        } else {
            format!(
                "$l=[Net.Sockets.TcpListener]::new([Net.IPAddress]::Loopback,{}); $l.Start(); Start-Sleep -Seconds 30",
                address.port()
            )
        };
        let arguments = format!(" -NoProfile -NonInteractive -Command \"{command}\"")
            .encode_utf16()
            .collect();
        let child = Child::start_with_arguments(&program, arguments)?;
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        loop {
            if before_listening || std::net::TcpStream::connect(address).is_ok() {
                println!("SIDECAR_STARTED={} {address}", child.pid());
                break;
            }
            if child.exited()? || std::time::Instant::now() >= deadline {
                return Err(io::Error::other("fixture failed to start"));
            }
            std::thread::sleep(std::time::Duration::from_millis(25));
        }
        std::thread::sleep(std::time::Duration::from_secs(20));
        child.stop()
    }

    #[test]
    fn job_close_reaps_real_process() -> io::Result<()> {
        let program = system_tool("WindowsPowerShell/v1.0/powershell.exe")?;
        let arguments = " -NoProfile -NonInteractive -Command Start-Sleep -Seconds 60"
            .encode_utf16()
            .collect();
        let child = Child::start_with_arguments(&program, arguments)?;
        assert!(!child.exited()?);
        child.stop()
    }

    #[test]
    fn process_creation_error_is_propagated() -> io::Result<()> {
        let missing = system_tool("mnemex-sidecar-test-missing.exe")?;
        assert!(Child::start_with_arguments(&missing, Vec::new()).is_err());
        Ok(())
    }
}
