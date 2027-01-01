"""Linux test fixture. Real SSH/SFTP and TLS, simulated Windows command results."""
import base64
import hashlib
import os
from pathlib import Path
import secrets
import socket
import subprocess
import tempfile
import threading
import time
import paramiko

ROOT = Path(__file__).resolve().parents[2]
BINARY = ROOT / "agent/target/debug/ACCPitWallAgent"
WIN = ROOT / "agent/target/x86_64-pc-windows-gnu/release/ACCPitWallAgent.exe"
SCRIPTS = ROOT / "agent/windows"
FILES = [SCRIPTS/"Bootstrap.ps1", SCRIPTS/"Install.ps1", WIN,
         ROOT/"src-tauri/resources/WinSW-x64.exe", ROOT/"acc-server.zip"]
SECRET = "  测试$'! " + secrets.token_hex() + "  "
KEY = paramiko.RSAKey.generate(2048)
LOCK = threading.Event()
events = []
uploaded = {}
errors = []


class Files(paramiko.SFTPServerInterface):
    def open(self, path, flags, attr):
        name = path.split("/")[-1]
        if name not in {f.name for f in FILES} | {"Upgrade.ps1"}:
            return paramiko.SFTP_PERMISSION_DENIED
        target = Path(data)/name
        uploaded[name] = target
        handle = paramiko.SFTPHandle(flags)
        handle.writefile = target.open("wb")
        return handle


class Server(paramiko.ServerInterface):
    def get_allowed_auths(self, username):
        return "publickey" if username == "keys-only" else "publickey,password"

    def check_auth_password(self, username, password):
        self.user = username
        events.append("login:" + username)
        return paramiko.AUTH_SUCCESSFUL if username in ("fixture","non-admin") and password == SECRET else paramiko.AUTH_FAILED

    def check_channel_request(self, kind, chanid):
        return paramiko.OPEN_SUCCEEDED if kind == "session" else paramiko.OPEN_FAILED_ADMINISTRATIVELY_PROHIBITED

    def check_channel_exec_request(self, channel, command):
        script = base64.b64decode(command.split()[-1]).decode("utf-16le")

        def reply():
            time.sleep(.015)
            try:
                assert SECRET not in script
                if self.user == "non-admin":
                    assert "PW_DIR=" in script
                    events.append("admin-check")
                    channel.sendall(b"PW_ERROR=NEED_ADMIN\r\n")
                    channel.send_exit_status(1)
                    return
                if "PW_DIR=" in script:
                    events.append("prepare")
                    ident = "a"*32
                    path = ("C:\\Program Files\\PitWall-Setup-"+ident).encode()
                    directory = base64.b64encode(path).decode()
                    response = f"PW_DIR={ident},{directory},{int('install' in events)}"
                elif "Upgrade.ps1" in script:
                    assert set(uploaded) == {"Upgrade.ps1", WIN.name}
                    for f in (SCRIPTS/"Upgrade.ps1", WIN):
                        assert f.read_bytes() == uploaded[f.name].read_bytes()
                        assert hashlib.sha256(f.read_bytes()).hexdigest() in script
                    assert hashlib.sha256((Path(data)/"cert.der").read_bytes()).hexdigest() in script
                    events.append("upgrade")
                    response = "PW_WORKER=started"
                elif "PW_STATE=" in script:
                    decision = script.split("$decision='")[1].split("'")[0]
                    if not decision:
                        assert events[-1] == "upgrade"
                        events.append("verify")
                        response = "PW_STATE=ready"
                    else:
                        assert events[-1] == "verify" and decision in ("commit", "abort")
                        events.append(decision)
                        response = "PW_STATE=" + ("done" if decision == "commit" else "restored")
                elif "Bootstrap.ps1" in script:
                    files = FILES[:1] if "install" in events else FILES
                    assert set(uploaded) == {p.name for p in files}
                    for f in files:
                        assert f.read_bytes() == uploaded[f.name].read_bytes()
                        if f.name != "WinSW-x64.exe":
                            assert hashlib.sha256(f.read_bytes()).hexdigest() in script
                    events.append("install")
                    response = "PW_PAIR="+subprocess.check_output([BINARY,"pair",data]).decode().strip()
                else:
                    assert "Remove-Item -LiteralPath" in script
                    uploaded.clear()
                    events.append("cleanup")
                    response = "OK"
                channel.sendall((response+"\r\n").encode())
                channel.send_exit_status(0)
            except Exception as exc:
                errors.append(type(exc).__name__)
                channel.send_exit_status(1)
            finally:
                channel.close()
        threading.Thread(target=reply,daemon=True).start()
        return True


def serve(listener):
    while not LOCK.is_set():
        try:
            conn,_ = listener.accept()
        except OSError:
            return
        transport = paramiko.Transport(conn)
        transport.add_server_key(KEY)
        transport.set_subsystem_handler("sftp",paramiko.SFTPServer,Files)
        try:
            transport.start_server(server=Server())
            channels = []
            while transport.is_active():
                channel = transport.accept(.1)
                if channel:
                    channels.append(channel)
        except (EOFError, OSError):
            pass
        finally:
            transport.close()


if __name__ == '__main__':
    with tempfile.TemporaryDirectory() as data, tempfile.TemporaryDirectory() as root, socket.socket() as listener:
        listener.bind(("127.0.0.1",0))
        listener.listen(5)
        threading.Thread(target=serve,args=(listener,),daemon=True).start()
        with socket.socket() as api:
            api.bind(("127.0.0.1",0))
            port=str(api.getsockname()[1])
        subprocess.run([BINARY,"init",data],check=True)
        agent=subprocess.Popen([BINARY,"serve",data,root,"127.0.0.1:"+port])
        try:
            env=dict(os.environ, PW_TEST_PASS=SECRET, PW_AGENT_PORT=port,
                     PW_SSH_PORT=str(listener.getsockname()[1]), CARGO_PROFILE_TEST_DEBUG="0")
            subprocess.run(["cargo","test","--locked","-j4","--lib","ssh_to_https","--","--ignored"],
                           env=env,cwd=ROOT/"src-tauri",check=True,timeout=120)
            expected = ["login:rejected","login:non-admin","admin-check"]
            expected += ["login:fixture","prepare","install","cleanup"]*2
            for decision in ("commit", "abort"):
                expected += ["login:fixture","prepare","upgrade","verify",decision,"cleanup"]
            assert not errors and events == expected, (errors,events)
            print("PASS SSH host key gate, SFTP byte match, cleanup, HTTPS pairing, upgrade commit and role mismatch rollback")
        finally:
            LOCK.set()
            agent.terminate()
            agent.wait()
