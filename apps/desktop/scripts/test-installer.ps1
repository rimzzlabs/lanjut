# Tests the installer with a name, an ID, a mutex, and folders of its own. It
# never touches a Lanjut that is installed, and it removes only what it made.
# The app opens on a desktop of its own, which nobody sees.
#
#   powershell -ExecutionPolicy Bypass -File apps\desktop\scripts\test-installer.ps1
#
# It needs the build of the ship profile, the license file, and Inno Setup 7, so run
# scripts/installer.ts first.

param(
    [string]$Exe = (Join-Path $PSScriptRoot "..\target\ship\lanjut.exe"),
    [string]$Licenses = (Join-Path $PSScriptRoot "..\target\licenses\THIRD-PARTY-LICENSES.txt"),
    [string]$Iscc = (Join-Path $env:LOCALAPPDATA "Programs\Inno Setup 7\ISCC.exe")
)

$ErrorActionPreference = "Stop"
$name = "Lanjut Installer Test"
$id = "9B7C1E54-6D2A-4F0E-8A37-2C5D9E1F4B60"
$mutex = "org.lanjut.desktop.test"
$script = Join-Path $PSScriptRoot "..\installer\lanjut.iss"
$languages = "en", "id", "fr", "es", "de", "pt", "zh"

$work = Join-Path $env:TEMP "lanjut-installer-$PID"
$data = Join-Path $work "data"
$app = Join-Path $env:LOCALAPPDATA "Programs\$name"
$shown = "$name Desktop"
$shortcut = Join-Path ([Environment]::GetFolderPath("Programs")) "$shown.lnk"
# The older Lanjut names its entry as the app. Here it opens an invented file.
$oldEntry = Join-Path ([Environment]::GetFolderPath("Programs")) "$name.lnk"
$entry = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\{$id}_is1"
$realApp = Join-Path $env:LOCALAPPDATA "Programs\Lanjut"
$failed = @()

Add-Type -TypeDefinition @"
using System;
using System.Collections.Generic;
using System.ComponentModel;
using System.Runtime.InteropServices;
using System.Text;
using System.Threading;

public static class Hidden {
    [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)]
    struct Startup {
        public int size; public string reserved; public string desktop; public string title;
        public int x, y, width, height, columns, rows, fill, flags;
        public short show, reserved2; public IntPtr more, input, output, error;
    }
    [StructLayout(LayoutKind.Sequential)]
    struct Started { public IntPtr process, thread; public int id, threadId; }
    delegate bool Look(IntPtr window, IntPtr data);

    [DllImport("user32", CharSet = CharSet.Unicode, SetLastError = true)]
    static extern IntPtr CreateDesktopW(string name, IntPtr device, IntPtr mode, int flags, uint access, IntPtr security);
    [DllImport("user32")] static extern bool CloseDesktop(IntPtr desktop);
    [DllImport("user32", SetLastError = true)] static extern bool SetThreadDesktop(IntPtr desktop);
    [DllImport("user32")] static extern bool EnumDesktopWindows(IntPtr desktop, Look look, IntPtr data);
    [DllImport("user32")] static extern int GetWindowThreadProcessId(IntPtr window, out int process);
    [DllImport("user32")] static extern bool IsWindowVisible(IntPtr window);
    [DllImport("user32", CharSet = CharSet.Unicode)] static extern int GetWindowTextW(IntPtr window, StringBuilder text, int length);
    [DllImport("user32", SetLastError = true)] static extern bool PostMessageW(IntPtr window, int message, IntPtr first, IntPtr second);
    [DllImport("kernel32", CharSet = CharSet.Unicode, SetLastError = true)]
    static extern bool CreateProcessW(string program, StringBuilder command, IntPtr a, IntPtr b, bool inherit, int flags, IntPtr environment, string folder, ref Startup startup, out Started started);
    [DllImport("kernel32")] static extern bool CloseHandle(IntPtr handle);

    static IntPtr desktop;
    static string name;

    public static void Open(string desktopName) {
        name = desktopName;
        desktop = CreateDesktopW(name, IntPtr.Zero, IntPtr.Zero, 0, 0x10000000, IntPtr.Zero);
        if (desktop == IntPtr.Zero) throw new Win32Exception();
    }
    public static void Close() { CloseDesktop(desktop); }

    public static int Start(string program, string arguments) {
        var startup = new Startup();
        startup.size = Marshal.SizeOf(startup);
        startup.desktop = name;
        Started started;
        var command = new StringBuilder("\"" + program + "\" " + arguments);
        if (!CreateProcessW(null, command, IntPtr.Zero, IntPtr.Zero, false, 0, IntPtr.Zero, null, ref startup, out started)) throw new Win32Exception();
        CloseHandle(started.thread);
        CloseHandle(started.process);
        return started.id;
    }

    static IntPtr Find(int process) {
        var found = IntPtr.Zero;
        EnumDesktopWindows(desktop, (window, data) => {
            int owner;
            GetWindowThreadProcessId(window, out owner);
            var text = new StringBuilder(64);
            GetWindowTextW(window, text, 64);
            if (owner == process && IsWindowVisible(window) && text.Length > 0) { found = window; return false; }
            return true;
        }, IntPtr.Zero);
        return found;
    }

    public static bool HasWindow(int process) { return Find(process) != IntPtr.Zero; }

    /// As the X of the window. Windows takes the message only from a thread of
    /// the same desktop.
    public static void AskToClose(int process) {
        Exception error = null;
        var thread = new Thread(() => {
            if (!SetThreadDesktop(desktop)) { error = new Win32Exception(); return; }
            if (!PostMessageW(Find(process), 0x10, IntPtr.Zero, IntPtr.Zero)) error = new Win32Exception();
        });
        thread.Start();
        thread.Join();
        if (error != null) throw error;
    }
}
"@

function Check([bool]$holds, [string]$what) {
    if ($holds) { "ok      $what" } else { "FAILED  $what"; $script:failed += $what }
}

function Get-Print([string]$path) {
    $files = Get-ChildItem -LiteralPath $path -Recurse -File | Sort-Object FullName
    ($files | ForEach-Object { "$($_.FullName) $((Get-FileHash -LiteralPath $_.FullName).Hash) $($_.LastWriteTimeUtc.Ticks)" }) -join "`n"
}

function Build([string]$version, [string]$source, [string[]]$more = @()) {
    $arguments = @(
        "/Qp", "`"/DAppName=$name`"", "`"/DAppId={{$id}`"", "/DMutex=$mutex", "/DVersion=$version",
        "`"/DExe=$source`"", "`"/DLicenses=$Licenses`"", "`"/DOutput=$work`"") + $more + "`"$script`""
    $done = Start-Process $Iscc -WindowStyle Hidden -Wait -PassThru -ArgumentList $arguments
    if ($done.ExitCode -ne 0) { throw "Inno Setup could not build version $version" }
    Join-Path $work "$name-$version-x64-setup.exe"
}

function Install([string]$file, [string]$language = "en") {
    $log = Join-Path $work "setup.log"
    (Start-Process $file -Wait -PassThru -ArgumentList "/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART", "/LANG=$language", "`"/LOG=$log`"").ExitCode
}

function Uninstall {
    $file = Join-Path $app "unins000.exe"
    $code = (Start-Process $file -Wait -PassThru -ArgumentList "/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART").ExitCode
    # The uninstaller runs on from a copy of itself, which removes the folder.
    for ($i = 0; $i -lt 50 -and (Test-Path -LiteralPath $app); $i++) { Start-Sleep -Milliseconds 100 }
    $code
}

function Start-Copy {
    $process = [Hidden]::Start((Join-Path $app "lanjut-desktop.exe"), "")
    for ($i = 0; $i -lt 100 -and -not [Hidden]::HasWindow($process); $i++) { Start-Sleep -Milliseconds 100 }
    Get-Process -Id $process
}

function Get-Target([string]$file) {
    if (Test-Path -LiteralPath $file) { (New-Object -ComObject WScript.Shell).CreateShortcut($file).TargetPath }
}

# What the setup of the older Lanjut does, each time that it runs.
function Write-OldEntry {
    $link = (New-Object -ComObject WScript.Shell).CreateShortcut($oldEntry)
    $link.TargetPath = $oldApp
    $link.Save()
    # Windows gives the long form of a short path back, as in PERSON~1.
    $script:oldTarget = Get-Target $oldEntry
    if ((Split-Path -Leaf $oldTarget) -ne "lanjut.exe") { throw "The invented entry opens '$oldTarget'" }
}

function Get-Hash([string]$file) { (Get-FileHash -LiteralPath $file).Hash }

# Two runs at once would install over each other. Windows lets go of the lock when
# a run ends in any way.
$isOnlyRun = $false
$lock = New-Object Threading.Mutex($true, "$mutex.run", [ref]$isOnlyRun)
if (-not $isOnlyRun) {
    $lock.Dispose()
    throw "Another installer test runs now. Start this one again when it is over."
}

if ((Test-Path -LiteralPath $app) -or (Test-Path $entry) -or (Test-Path -LiteralPath $shortcut) -or (Test-Path -LiteralPath $oldEntry)) {
    throw "An old test left something at $app. Look at it, and remove it by hand."
}
$realBefore = if (Test-Path -LiteralPath $realApp) { Get-Print $realApp } else { "" }
$oldApp = Join-Path $work "older\lanjut.exe"
$oldTarget = $null
$copies = @()

try {
    New-Item -ItemType Directory -Path $data | Out-Null
    # The same exe with one more byte at its end works, and is another file.
    $newer = Join-Path $work "newer.exe"
    Copy-Item -LiteralPath $Exe -Destination $newer
    $end = [IO.File]::Open($newer, 'Append')
    $end.WriteByte(0)
    $end.Close()
    $old = Build "0.0.1" (Resolve-Path $Exe)
    $new = Build "0.0.2" $newer
    # As the first installers were: the entry and the file have the names of the
    # older Lanjut.
    $first = Build "0.0.0" (Resolve-Path $Exe) "`"/DShownName=$name`"", "/DExeFile=lanjut.exe"
    $exe1 = Get-Hash $Exe
    $exe2 = Get-Hash $newer
    $installed = Join-Path $app "lanjut-desktop.exe"
    $firstInstalled = Join-Path $app "lanjut.exe"

    "-- a new installation"
    Check ((Install $old) -eq 0) "it installs"
    Check ((Get-Hash $installed) -eq $exe1) "the app is there"
    foreach ($file in "LICENSE.txt", "OFL.txt", "THIRD-PARTY-LICENSES.txt") {
        Check ((Get-Item -LiteralPath (Join-Path $app $file)).Length -gt 1000) "$file is there"
    }
    Check ((Get-Target $shortcut) -eq $installed) "the Start menu opens the app"
    $listed = Get-ItemProperty $entry
    Check ($listed.DisplayName -eq $shown -and $listed.Publisher -eq "Lanjut" -and $listed.DisplayVersion -eq "0.0.1") "Windows lists the app, its publisher, and its version"
    Check ($listed.DisplayIcon -eq $installed) "Windows lists the icon"

    "-- the app runs"
    $env:LANJUT_DATA_DIR = $data
    $env:LANJUT_MUTEX = $mutex
    [Hidden]::Open("lanjut-test-$PID")
    $copies = @(Start-Copy)
    Check (-not $copies[0].HasExited) "the installed app starts"
    $said = Join-Path $work "said.txt"
    $tested = Start-Process $installed -Wait -PassThru -ArgumentList "--smoke-test=none" -RedirectStandardError $said
    Check ($tested.ExitCode -eq 1 -and (Get-Content -Raw $said) -match "no smoke test") "the app says that it has no smoke test"
    Check ((Install $new) -ne 0) "an update waits for one copy"
    $copies += Start-Copy
    [Hidden]::AskToClose($copies[0].Id)
    Check ($copies[0].WaitForExit(10000)) "the first copy closes"
    Check ((Install $new) -ne 0) "an update waits for the second copy"
    Check ((Uninstall) -ne 0) "an uninstall waits for it too"
    Check ((Get-Hash $installed) -eq $exe1) "the old app is still whole"
    [Hidden]::AskToClose($copies[1].Id)
    Check ($copies[1].WaitForExit(10000)) "the second copy closes"

    # What the app wrote, and a file that no version of the app knows.
    New-Item -ItemType Directory -Force -Path (Join-Path $data "resumes") | Out-Null
    [IO.File]::WriteAllBytes((Join-Path $data "resumes\kept.json"), [byte[]](0..255))
    $before = Get-Print $data

    "-- an update"
    Check ((Install $new) -eq 0) "it updates"
    Check ((Get-Hash $installed) -eq $exe2) "the new app is there"
    Check ((Get-ItemProperty $entry).DisplayVersion -eq "0.0.2") "Windows lists the new version"
    Check (@(Get-ChildItem -LiteralPath $app -Filter "unins*.exe").Count -eq 1) "one uninstaller is left"
    Check ((Get-Print $data) -eq $before) "the data is the same to the byte"

    "-- an uninstall"
    Check ((Uninstall) -eq 0) "it uninstalls"
    Check (-not (Test-Path -LiteralPath $app)) "the folder is gone"
    Check (-not (Test-Path -LiteralPath $shortcut)) "the shortcut is gone"
    Check (-not (Test-Path $entry)) "Windows does not list it"
    Check ((Get-Print $data) -eq $before) "the data is the same to the byte"

    "-- beside the older Lanjut"
    New-Item -ItemType Directory -Path (Split-Path $oldApp) | Out-Null
    [IO.File]::WriteAllText($oldApp, "invented")
    Write-OldEntry
    Check ((Install $old) -eq 0 -and (Get-Target $shortcut) -eq $installed) "the app gets an entry of its own"
    Check ((Get-Target $oldEntry) -eq $oldTarget) "the older entry stays after an installation"
    Write-OldEntry
    Check ((Get-Target $shortcut) -eq $installed) "our entry stays when the older app comes again"
    Check ((Install $new) -eq 0 -and (Get-Target $oldEntry) -eq $oldTarget) "the older entry stays after an update"
    Check ((Uninstall) -eq 0 -and (Get-Target $oldEntry) -eq $oldTarget) "the older entry stays after an uninstall"
    Check (-not (Test-Path -LiteralPath $shortcut)) "our entry is gone"
    Remove-Item -LiteralPath $oldEntry

    "-- an update from the first installers"
    Check ((Install $first) -eq 0 -and (Get-Target $oldEntry) -eq $firstInstalled) "the first installers used the older names"
    Check ((Install $new) -eq 0 -and (Get-Target $shortcut) -eq $installed) "the entry has the new name"
    Check (-not (Test-Path -LiteralPath $oldEntry)) "the entry with the older name is gone"
    Check (-not (Test-Path -LiteralPath $firstInstalled)) "so is the file with the older name"
    Check ((Get-ItemProperty $entry).DisplayName -eq $shown) "Windows lists the new name"
    Check ((Uninstall) -eq 0 -and -not (Test-Path -LiteralPath $app)) "it uninstalls"
    Check ((Install $first) -eq 0) "the first installer again"
    Write-OldEntry
    Check ((Install $new) -eq 0 -and (Get-Target $oldEntry) -eq $oldTarget) "an update leaves the entry that the older app took over"
    Check ((Uninstall) -eq 0 -and (Get-Target $oldEntry) -eq $oldTarget) "so does the uninstall after it"
    Remove-Item -LiteralPath $oldEntry

    "-- each language"
    foreach ($language in $languages) {
        $code = Install $old $language
        $used = (Get-ItemProperty $entry)."Inno Setup: Language"
        Check ($code -eq 0 -and $used -eq $language -and (Uninstall) -eq 0) "$language installs and uninstalls"
    }
    $realAfter = if (Test-Path -LiteralPath $realApp) { Get-Print $realApp } else { "" }
    Check ($realAfter -eq $realBefore) "an installed Lanjut is as before"
} finally {
    foreach ($copy in $copies) { if (-not $copy.HasExited) { $copy.Kill(); $copy.WaitForExit() } }
    if (Test-Path -LiteralPath (Join-Path $app "unins000.exe")) { Uninstall | Out-Null }
    if ($oldTarget -and (Get-Target $oldEntry) -eq $oldTarget) { Remove-Item -LiteralPath $oldEntry }
    [Hidden]::Close()
    Remove-Item -LiteralPath $work -Recurse -Force
    Remove-Item Env:LANJUT_DATA_DIR, Env:LANJUT_MUTEX -ErrorAction SilentlyContinue
    $lock.Dispose()
}

if ($failed.Count -gt 0) { "$($failed.Count) checks failed"; exit 1 }
"all checks passed"
