// Runs under the existing ACC WinSW service identity, never the management
// identity. Only the accServer.exe in the service working directory is run.
use super::*;
use std::{
    io::{self, Write},
    os::windows::io::{AsHandle, AsRawHandle, FromRawHandle, OwnedHandle},
    process::{Command, Stdio},
    time::{Instant, SystemTime},
};
use windows_sys::Win32::{Foundation::*, System::Console::*};

const WIDTH: i16 = 512;
const HEIGHT: i16 = 512;
type Marker = [u16; 5];

struct Screen {
    handle: OwnedHandle,
    mark: Option<Marker>,
    serial: u32,
}
fn check(success: i32) -> io::Result<()> {
    if success == 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(())
    }
}
impl Screen {
    fn create() -> io::Result<Self> {
        // WinSW usually has no console. Never inspect an inherited window.
        unsafe {
            FreeConsole();
            check(AllocConsole()).map_err(|e| io::Error::other(format!("allocate {e}")))?;
            let h = CreateConsoleScreenBuffer(
                GENERIC_READ | GENERIC_WRITE,
                3,
                std::ptr::null(),
                CONSOLE_TEXTMODE_BUFFER,
                std::ptr::null(),
            );
            if h == INVALID_HANDLE_VALUE || h.is_null() {
                return Err(io::Error::last_os_error());
            }
            let handle = OwnedHandle::from_raw_handle(h);
            check(SetConsoleScreenBufferSize(
                h,
                COORD {
                    X: WIDTH,
                    Y: HEIGHT,
                },
            ))?;
            check(SetConsoleMode(
                h,
                ENABLE_PROCESSED_OUTPUT | ENABLE_WRAP_AT_EOL_OUTPUT,
            ))?;
            let screen = Self {
                handle,
                mark: None,
                serial: 0,
            };
            screen.row(0)?;
            Ok(screen)
        }
    }
    fn row(&self, y: i16) -> io::Result<[u16; WIDTH as usize]> {
        let mut data = [0; WIDTH as usize];
        let mut count = 0;
        unsafe {
            check(ReadConsoleOutputCharacterW(
                self.handle.as_raw_handle(),
                data.as_mut_ptr(),
                WIDTH as u32,
                COORD { X: 0, Y: y },
                &mut count,
            ))?;
        }
        if count != WIDTH as u32 {
            return Err(io::ErrorKind::UnexpectedEof.into());
        }
        Ok(data)
    }
    fn marker(&self, y: i16) -> io::Result<Marker> {
        let mut mark = [0; 5];
        let mut n = 0;
        unsafe {
            check(ReadConsoleOutputAttribute(
                self.handle.as_raw_handle(),
                mark.as_mut_ptr(),
                5,
                COORD { X: 0, Y: y },
                &mut n,
            ))?;
        }
        if n != 5 {
            return Err(io::ErrorKind::UnexpectedEof.into());
        }
        Ok(mark)
    }
    fn drain(&mut self) -> io::Result<Vec<String>> {
        let h = self.handle.as_raw_handle();
        let mut info = CONSOLE_SCREEN_BUFFER_INFO::default();
        unsafe {
            check(GetConsoleScreenBufferInfo(h, &mut info))?;
        }
        let end = info.dwCursorPosition.Y;
        if end == 0 || Some(self.marker(end - 1)?) == self.mark {
            return Ok(vec![]);
        }
        // Stamp the attributes (not text) on the newest complete line. If
        // output scrolls mid-read, retry from the previous committed stamp.
        self.serial = self.serial.wrapping_add(1);
        let [a, b, c, d] = self.serial.to_le_bytes();
        let stamp = [0x5a, a as u16, b as u16, c as u16, d as u16];
        let mut written = 0;
        unsafe {
            check(WriteConsoleOutputAttribute(
                h,
                stamp.as_ptr(),
                5,
                COORD { X: 0, Y: end - 1 },
                &mut written,
            ))?;
        }
        if written != 5 {
            return Err(io::ErrorKind::WriteZero.into());
        }
        let mut lines = Vec::new();
        for y in (0..end).rev() {
            if Some(self.marker(y)?) == self.mark {
                break;
            }
            if y == 0 && self.mark.is_some() {
                return Err(io::ErrorKind::InvalidData.into());
            }
            let row = self.row(y)?;
            lines.push(
                String::from_utf16_lossy(&row)
                    .trim_end_matches([' ', '\0'])
                    .to_owned(),
            );
        }
        if self.marker(end - 1)? != stamp {
            return Ok(vec![]);
        }
        self.mark = Some(stamp);
        lines.reverse();
        Ok(lines)
    }
}

// Keep the host alive while WinSW sends Ctrl+C to the child and waits for it.
// The handler is process-local, so the child retains normal Ctrl+C handling.
unsafe extern "system" fn ctrl(event: u32) -> i32 {
    i32::from(event == CTRL_C_EVENT || event == CTRL_BREAK_EVENT)
}

pub fn run() -> Result<()> {
    let root = std::env::current_dir()?;
    let exe = root.join("accServer.exe");
    config::safe(&exe)?;
    ensure!(exe.is_file(), "missing accServer.exe");
    // Preserve the pipe before AllocConsole can reset the standard handles.
    let pipe = io::stdout().as_handle().try_clone_to_owned()?;
    let mut output = fs::File::from(pipe);
    let mut command = Command::new(&exe);
    command.stdin(Stdio::null());
    let path = root.join(".pitwall-console.log");
    let mut open = || -> Result<_> {
        config::safe(&path)?;
        if path.try_exists()? {
            fs::remove_file(&path)?;
        }
        let file = fs::File::create_new(&path)?;
        let screen = Screen::create()?;
        command
            .stdout(Stdio::from(screen.handle.try_clone()?))
            .stderr(Stdio::from(screen.handle.try_clone()?));
        Ok((screen, file))
    };
    let capture = open();
    unsafe {
        SetConsoleCtrlHandler(Some(ctrl), 1);
    }
    let start = Instant::now();
    let at = timing::timestamp(SystemTime::now());
    let attempt = capture
        .as_ref()
        .map_err(|e| e.to_string())
        .and_then(|_| command.spawn().map_err(|e| format!("launch {e}")));
    let mut child = match attempt {
        Ok(child) => child,
        Err(error) => {
            let _ = writeln!(
                output,
                "Pit Wall: console unavailable ({error}), using log files"
            );
            let status = command
                .stdout(Stdio::from(output.try_clone()?))
                .stderr(Stdio::from(output))
                .status()?;
            std::process::exit(status.code().unwrap_or(1));
        }
    };
    let (mut screen, mut file) = capture?;
    let pid = child.id();
    let mut beat = 0;
    let mut observed = false;
    let mut active = true;
    loop {
        let done = child.try_wait()?;
        if active {
            let result = (|| -> io::Result<()> {
                let tick = start.elapsed().as_millis() as u64;
                if observed && tick >= beat {
                    writeln!(file, "{pid} {at} {tick}: heartbeat")?;
                    beat = tick + 1000;
                }
                for line in screen.drain()? {
                    if timing::is_event(&line) {
                        observed = true;
                        writeln!(file, "{pid} {at} {tick}: {line}")?;
                    }
                    let _ = writeln!(output, "{line}\r");
                }
                Ok(())
            })();
            if let Err(err) = result {
                active = false;
                let _ = writeln!(file, "{pid} {at} {}: fallback", start.elapsed().as_millis());
                let _ = writeln!(
                    output,
                    "Pit Wall: console read failed ({err}), using native log"
                );
            }
        }
        if let Some(status) = done {
            std::process::exit(status.code().unwrap_or(1));
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}
