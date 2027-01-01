; The installer of Lanjut for Windows, for Inno Setup 7. It installs for the
; person who runs it and never asks for an administrator. It writes and removes
; only its own folder, so the work of the person stays where it is.
;
; Build it with `bun apps/desktop/scripts/installer.ts`, which gives:
;   Exe       the build of the ship profile
;   Licenses  the file of scripts/licenses.ts
;   Output    the folder for the installer
;   Sign      only for a signed build: the name of a sign tool
; The other names are here so that a test can use names of its own.

#ifndef AppName
  #define AppName "Lanjut"
#endif
; The name in the Start menu and in the list of apps. The older Lanjut (1.8) has
; a Lanjut.lnk there, so a name of our own keeps the two apart in any order.
#ifndef ShownName
  #define ShownName AppName + " Desktop"
#endif
; The installed file. The setup of the older Lanjut ends each lanjut.exe that
; runs, by its name only, and then Lanjut could not save.
#ifndef ExeFile
  #define ExeFile "lanjut-desktop.exe"
#endif
#ifndef AppId
  #define AppId "{{CA4E6F7A-F31F-4138-A8D4-80EDA3A31F0F}"
#endif
; The app holds this mutex while it runs (src/running.rs).
#ifndef Mutex
  #define Mutex "org.lanjut.desktop"
#endif
#ifndef Version
  #define Version GetStringFileInfo(Exe, "ProductVersion")
#endif
#define Root SourcePath + "..\..\.."
#define Site "https://lanjut.org"
#define Repository "https://github.com/rimzzlabs/lanjut"

[Setup]
AppId={#AppId}
AppName={#ShownName}
AppVersion={#Version}
AppVerName={#ShownName}
AppPublisher=Lanjut
AppPublisherURL={#Site}
AppSupportURL={#Repository}/issues
VersionInfoVersion={#Version}
PrivilegesRequired=lowest
DefaultDirName={autopf}\{#AppName}
UninstallDisplayName={#ShownName}
; The list of the first installers holds Lanjut.lnk, which can belong to the
; older Lanjut now. A new list names only what this installer writes, so a file
; that a later version drops needs a line in [InstallDelete].
UninstallLogMode=overwrite
UninstallDisplayIcon={app}\{#ExeFile}
SetupArchitecture=x64
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
; Older versions of Windows lack icuuc.dll, which the app needs.
MinVersion=10.0.15063
; The person closes Lanjut, so it can save and ask first.
AppMutex={#Mutex}
SetupMutex={#Mutex}.setup
RestartApplications=no
DisableDirPage=yes
DisableProgramGroupPage=yes
ShowLanguageDialog=no
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern dynamic
SetupIconFile={#Root}\apps\web\public\favicon.ico
WizardImageFile=
WizardSmallImageFile={#Root}\apps\web\public\favicon-192x192.png
OutputDir={#Output}
OutputBaseFilename={#AppName}-{#Version}-x64-setup
#ifdef Sign
SignTool={#Sign}
SignedUninstaller=yes
#endif

; Indonesian.isl comes from the unofficial translations of Inno Setup 7.1.1.
[Languages]
Name: "en"; MessagesFile: "compiler:Default.isl"
Name: "id"; MessagesFile: "Indonesian.isl"
Name: "fr"; MessagesFile: "compiler:Languages\French.isl"
Name: "es"; MessagesFile: "compiler:Languages\Spanish.isl"
Name: "de"; MessagesFile: "compiler:Languages\German.isl"
Name: "pt"; MessagesFile: "compiler:Languages\BrazilianPortuguese.isl"
Name: "zh"; MessagesFile: "compiler:Languages\ChineseSimplified.isl"

[Messages]
en.FinishedLabel=[name] is installed. You find it in the Start menu.
id.FinishedLabel=[name] sudah terpasang. Kamu bisa menemukannya di menu Start.
fr.FinishedLabel=[name] est installé. Vous le trouverez dans le menu Démarrer.
es.FinishedLabel=[name] está instalado. Lo encontrarás en el menú Inicio.
de.FinishedLabel=[name] ist installiert. Du findest es im Startmenü.
pt.FinishedLabel=O [name] está instalado. Você o encontra no menu Iniciar.
zh.FinishedLabel=[name] 已安装。你可以在“开始”菜单中找到它。
en.ConfirmUninstall=Do you want to remove %1? Your résumés stay on this PC.
id.ConfirmUninstall=Hapus %1? Resume kamu tetap ada di PC ini.
fr.ConfirmUninstall=Voulez-vous supprimer %1 ? Vos CV restent sur ce PC.
es.ConfirmUninstall=¿Quieres eliminar %1? Tus CV se quedan en este PC.
de.ConfirmUninstall=Möchtest du %1 entfernen? Deine Lebensläufe bleiben auf diesem PC.
pt.ConfirmUninstall=Quer remover o %1? Seus currículos continuam neste PC.
zh.ConfirmUninstall=要移除 %1 吗？你的简历会保留在这台电脑上。

; The new list must hold the folder too.
[Dirs]
Name: "{app}"; Flags: uninsalwaysuninstall

; The file of the first installers, and their entry, unless it opens another
; program.
[InstallDelete]
Type: files; Name: "{app}\lanjut.exe"
Type: files; Name: "{autoprograms}\{#AppName}.lnk"; Check: IsOurOldEntry

[Files]
#ifdef Sign
Source: "{#Exe}"; DestDir: "{app}"; DestName: "{#ExeFile}"; Flags: ignoreversion signonce
#else
Source: "{#Exe}"; DestDir: "{app}"; DestName: "{#ExeFile}"; Flags: ignoreversion
#endif
Source: "{#Root}\LICENSE"; DestDir: "{app}"; DestName: "LICENSE.txt"; Flags: ignoreversion
Source: "{#Root}\apps\web\public\fonts\OFL.txt"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Licenses}"; DestDir: "{app}"; DestName: "THIRD-PARTY-LICENSES.txt"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\{#ShownName}"; Filename: "{app}\{#ExeFile}"; WorkingDir: "{app}"

[Run]
Filename: "{app}\{#ExeFile}"; Description: "{cm:LaunchProgram,{#ShownName}}"; Flags: nowait postinstall skipifsilent

[Code]
{ An entry that cannot be read stays. }
function IsOurOldEntry(): Boolean;
var
  Entry: String;
  Shell, Link: Variant;
begin
  Result := False;
  Entry := ExpandConstant('{autoprograms}\{#AppName}.lnk');
  if FileExists(Entry) then
    try
      Shell := CreateOleObject('WScript.Shell');
      Link := Shell.CreateShortcut(Entry);
      Result := CompareText(Link.TargetPath, ExpandConstant('{app}\lanjut.exe')) = 0;
    except
    end;
end;
