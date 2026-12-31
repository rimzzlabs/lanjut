# Runs the test of a copy with a clipboard of its own, and prints what the copy
# left there. The test copies for real. It never does so on the clipboard of the
# person: that one belongs to another window station, and this script only asks
# it for its change number.
#
#   powershell -NoProfile -ExecutionPolicy Bypass -File apps/desktop/scripts/own-clipboard.ps1 `
#     -Exe <the test program that `cargo test --no-run` names> -Last copy|plain
param([string]$Exe, [ValidateSet('copy', 'plain')][string]$Last = 'copy', [int]$Seconds = 60)
$Exe = (Resolve-Path $Exe).Path
$Out = [IO.Path]::GetTempFileName()
$Test = '--ignored --exact --nocapture rich::clipboard::tests::a_copy_takes_its_format_to_other_programs'
$env:LANJUT_OWN_CLIPBOARD = $Last
Add-Type -TypeDefinition @'
using System; using System.Runtime.InteropServices; using System.Text; using System.IO;
public static class Station {
  [StructLayout(LayoutKind.Sequential, CharSet=CharSet.Unicode)] struct SI { public int cb; public string r; public string desktop; public string title; public int x,y,w,h,cx,cy,fill,flags; public short show; public short r2; public IntPtr r3,i,o,e; }
  [StructLayout(LayoutKind.Sequential)] struct PI { public IntPtr p,t; public int pid,tid; }
  [StructLayout(LayoutKind.Sequential)] struct SA { public int n; public IntPtr d; public bool inherit; }
  [DllImport("user32", CharSet=CharSet.Unicode, SetLastError=true)] static extern IntPtr CreateWindowStationW(string n, int f, uint a, IntPtr s);
  [DllImport("user32", SetLastError=true)] static extern bool SetProcessWindowStation(IntPtr h);
  [DllImport("user32")] static extern IntPtr GetProcessWindowStation();
  [DllImport("user32", CharSet=CharSet.Unicode, SetLastError=true)] static extern IntPtr CreateDesktopW(string n, IntPtr d, IntPtr m, int f, uint a, IntPtr s);
  [DllImport("user32", CharSet=CharSet.Unicode, SetLastError=true)] static extern bool GetUserObjectInformationW(IntPtr h, int i, StringBuilder s, int n, out int need);
  [DllImport("user32")] static extern uint GetClipboardSequenceNumber();
  [DllImport("user32", SetLastError=true)] static extern bool OpenClipboard(IntPtr h);
  [DllImport("user32")] static extern bool CloseClipboard();
  [DllImport("user32")] static extern uint EnumClipboardFormats(uint f);
  [DllImport("user32", CharSet=CharSet.Unicode)] static extern int GetClipboardFormatNameW(uint f, StringBuilder s, int n);
  [DllImport("user32")] static extern IntPtr GetClipboardData(uint f);
  [DllImport("kernel32")] static extern IntPtr GlobalLock(IntPtr h);
  [DllImport("kernel32")] static extern bool GlobalUnlock(IntPtr h);
  [DllImport("kernel32")] static extern UIntPtr GlobalSize(IntPtr h);
  [DllImport("kernel32", CharSet=CharSet.Unicode, SetLastError=true)] static extern IntPtr CreateFileW(string n, uint a, uint s, ref SA sa, uint c, uint f, IntPtr t);
  [DllImport("kernel32", CharSet=CharSet.Unicode, SetLastError=true)] static extern bool CreateProcessW(string a, StringBuilder c, IntPtr p, IntPtr t, bool inherit, uint f, IntPtr e, string d, ref SI s, out PI o);
  [DllImport("kernel32")] static extern uint WaitForSingleObject(IntPtr h, uint ms);
  [DllImport("kernel32")] static extern bool GetExitCodeProcess(IntPtr h, out uint c);
  [DllImport("kernel32")] static extern bool TerminateProcess(IntPtr h, uint c);
  [DllImport("kernel32")] static extern bool CloseHandle(IntPtr h);
  static Exception Bad(string what) { return new Exception(what + " " + Marshal.GetLastWin32Error()); }
  public static void Run(string exe, string args, string log, int seconds) {
    IntPtr mine = GetProcessWindowStation(); uint before = GetClipboardSequenceNumber();
    IntPtr own = CreateWindowStationW(null, 0, 0x37F | 0x000F0000, IntPtr.Zero); if (own == IntPtr.Zero) throw Bad("station");
    if (!SetProcessWindowStation(own)) throw Bad("enter");
    try {
      int need; var name = new StringBuilder(256); GetUserObjectInformationW(own, 2, name, 512, out need);
      if (name.ToString().ToLower() == "winsta0") throw new Exception("not a station of its own");
      if (CreateDesktopW("default", IntPtr.Zero, IntPtr.Zero, 0, 0x1FF | 0x000F0000, IntPtr.Zero) == IntPtr.Zero) throw Bad("desktop");
      Console.WriteLine("station " + name + ", clipboard number " + GetClipboardSequenceNumber());
      var sa = new SA(); sa.n = Marshal.SizeOf(typeof(SA)); sa.inherit = true;
      IntPtr file = CreateFileW(log, 0x40000000, 3, ref sa, 2, 0x80, IntPtr.Zero);
      var si = new SI(); si.cb = Marshal.SizeOf(typeof(SI)); si.desktop = name + "\\default"; si.flags = 0x100; si.o = file; si.e = file; PI pi;
      if (!CreateProcessW(null, new StringBuilder("\"" + exe + "\" " + args), IntPtr.Zero, IntPtr.Zero, true, 0x08000000, IntPtr.Zero, null, ref si, out pi)) throw Bad("start");
      if (WaitForSingleObject(pi.p, (uint)seconds * 1000) != 0) { TerminateProcess(pi.p, 9); Console.WriteLine("stopped after the time limit"); }
      uint code; GetExitCodeProcess(pi.p, out code); CloseHandle(file); Console.WriteLine("exit " + code);
      if (!OpenClipboard(IntPtr.Zero)) throw Bad("open");
      for (uint f = EnumClipboardFormats(0); f != 0; f = EnumClipboardFormats(f)) {
        var n = new StringBuilder(128); GetClipboardFormatNameW(f, n, 128); IntPtr h = GetClipboardData(f); string text = "";
        if (h != IntPtr.Zero && (f == 13 || n.ToString() == "HTML Format")) { IntPtr p = GlobalLock(h); int size = (int)GlobalSize(h); var bytes = new byte[size]; Marshal.Copy(p, bytes, 0, size); GlobalUnlock(h);
          text = (f == 13 ? Encoding.Unicode : Encoding.UTF8).GetString(bytes); int end = text.IndexOf('\0'); if (end >= 0) text = text.Substring(0, end); }
        Console.WriteLine("format " + f + " " + n + "\n" + text);
      }
      CloseClipboard();
    } finally { SetProcessWindowStation(mine); Console.WriteLine("the person's clipboard: number " + before + " before, " + GetClipboardSequenceNumber() + " after"); }
  }
}
'@
[Console]::OutputEncoding = [Text.Encoding]::UTF8
try { [Station]::Run($Exe, $Test, $Out, $Seconds) }
finally {
  Remove-Item Env:LANJUT_OWN_CLIPBOARD
  Get-Content $Out -Encoding UTF8 | Select-Object -Last 12
  Remove-Item $Out
}
