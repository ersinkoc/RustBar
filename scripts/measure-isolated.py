"""Run measure.ps1 on a disposable Win32 desktop without changing the input desktop."""
import argparse
import ctypes as win
from ctypes.wintypes import DWORD, HANDLE, LPWSTR, WORD
from pathlib import Path
import os
import shutil
import uuid


class Startup(win.Structure):
    _fields_ = [
        ("size", DWORD), ("reserved", LPWSTR), ("desktop", LPWSTR), ("title", LPWSTR),
        ("dimensions", DWORD * 7), ("flags", DWORD), ("show", WORD),
        ("reserved_size", WORD), ("handles", HANDLE * 4),
    ]


class Process(win.Structure):
    _fields_ = [("process", HANDLE), ("thread", HANDLE), ("pid", DWORD), ("tid", DWORD)]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--mode", choices=["visible", "hidden", "motion", "all", "portable", "displays", "missing-display", "meter", "transparency", "history", "meetings", "peek", "work-sets", "smart"], default="all")
    parser.add_argument("--reuse", action="store_true", help="Use target/rustbar-bench.exe")
    args = parser.parse_args()
    os.environ['RUSTBAR_PRIVATE_BENCH'] = '1'
    root = Path(__file__).resolve().parents[1]
    pwsh = shutil.which("pwsh")
    if not pwsh:
        raise RuntimeError("Install PowerShell 7 first")
    user, kernel = win.windll.user32, win.windll.kernel32
    user.CreateDesktopW.restype = HANDLE
    name = "RustBar.Bench." + uuid.uuid4().hex
    desktop = HANDLE(user.CreateDesktopW(name, None, None, 0, 0x01FF, None))
    if not desktop:
        raise win.WinError()
    try:
        start = Startup()
        start.size = win.sizeof(start)
        start.desktop = name
        start.flags = 1  # STARTF_USESHOWWINDOW with SW_HIDE
        child = Process()
        reuse = " -Reuse" if args.reuse else ""
        log = f"private-{args.mode}.log"
        if args.mode == "smart":
            task = "./scripts/test-smart.ps1"
        elif args.mode == "work-sets":
            task = "cargo test --locked --release work_sets::native_round_trip -- --ignored --exact --nocapture"
        elif args.mode == "peek":
            task = "cargo test --locked --release pull::tests::native_peek_lifecycle -- --ignored --exact --nocapture"
        elif args.mode == "meetings":
            task = "./packaging/test-meeting.ps1 -Pair"
        elif args.mode == "missing-display":
            task = "./scripts/test-displays.ps1 -MissingDisplay"
        elif args.mode in ("meter", "portable", "displays", "transparency", "history"):
            task = f"./scripts/test-{args.mode}.ps1"
        else:
            task = f"./scripts/measure.ps1 -Mode {args.mode}{reuse}"
        check = "if ($LASTEXITCODE) { exit 1 }" if args.mode in ("peek", "work-sets") else ""
        command = win.create_unicode_buffer(
            f'pwsh.exe -NoProfile -NonInteractive -Command "'
            f'try {{ {task} *> {log}; {check} }} catch {{ $_ | Out-String >> {log}; exit 1 }}"'
        )
        if not kernel.CreateProcessW(pwsh, command, None, None, False, 0x08000000,
                                    None, str(root), win.byref(start), win.byref(child)):
            raise win.WinError()
        kernel.CloseHandle(HANDLE(child.thread))
        process = HANDLE(child.process)
        try:
            print(f"Running on a private desktop. Follow {log} for progress.", flush=True)
            result = DWORD()
            if kernel.WaitForSingleObject(process, -1) != 0:
                raise win.WinError()
            if not kernel.GetExitCodeProcess(process, win.byref(result)):
                raise win.WinError()
            if result.value:
                raise SystemExit(f"Private desktop check failed. See {log}")
        finally:
            kernel.CloseHandle(process)
    finally:
        user.CloseDesktop(desktop)


if __name__ == "__main__":
    main()
