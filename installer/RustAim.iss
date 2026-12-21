; The Windows installer, RustAim-setup-<version>.exe. Built by Inno Setup 6 in the release workflow:
;   iscc /DVersion=0.6.0 /DExe=path\to\RustAim.exe /DNotices=path\to\THIRD-PARTY-NOTICES.txt installer\RustAim.iss
; It installs for the current user only, so it never asks for administrator rights.

#ifndef Version
  #error Pass the version, such as /DVersion=0.6.0
#endif
#ifndef Exe
  #define Exe "..\target\release\rustaim.exe"
#endif

[Setup]
; Never change AppId: Windows finds an installed RustAim by it, to update or uninstall it.
AppId={{6E0C5B7A-3F2D-4C8E-9A61-52B7D4E1F0A3}
AppName=RustAim
AppVersion={#Version}
AppVerName=RustAim {#Version}
AppPublisher=RustAim
AppPublisherURL=https://github.com/handy-z1/RustAim
AppSupportURL=https://github.com/handy-z1/RustAim/issues
AppUpdatesURL=https://github.com/handy-z1/RustAim/releases/latest
AppCopyright=MIT OR Apache-2.0
VersionInfoVersion={#Version}
VersionInfoDescription=RustAim setup
PrivilegesRequired=lowest
; %LOCALAPPDATA%\Programs\RustAim, because it installs for the current user.
DefaultDirName={autopf}\RustAim
DisableProgramGroupPage=yes
DisableDirPage=auto
DisableReadyPage=yes
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
SetupIconFile=..\assets\rustaim.ico
UninstallDisplayIcon={app}\RustAim.exe
UninstallDisplayName=RustAim
WizardStyle=modern
; RustAim ends properly when Windows asks, so an update or uninstall can close it first.
CloseApplications=yes
RestartApplications=no
Compression=lzma2/max
SolidCompression=yes
OutputDir=..\dist
OutputBaseFilename=RustAim-setup-{#Version}

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "{#Exe}"; DestDir: "{app}"; DestName: "RustAim.exe"; Flags: ignoreversion
Source: "..\LICENSE-MIT"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE-APACHE"; DestDir: "{app}"; Flags: ignoreversion
#ifdef Notices
Source: "{#Notices}"; DestDir: "{app}"; DestName: "THIRD-PARTY-NOTICES.txt"; Flags: ignoreversion
#endif

[Icons]
Name: "{autoprograms}\RustAim"; Filename: "{app}\RustAim.exe"
Name: "{autodesktop}\RustAim"; Filename: "{app}\RustAim.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\RustAim.exe"; Description: "{cm:LaunchProgram,RustAim}"; Flags: nowait postinstall skipifsilent

[Code]
const
  RunKey = 'Software\Microsoft\Windows\CurrentVersion\Run';
  ApprovedKey = 'Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run';

// Asks a running RustAim to end, as Windows does at sign-out, and waits until it has, so its exe can be
// replaced or removed. taskkill returns 128 once no RustAim is left.
procedure EndRustAim;
var
  Code, Tries: Integer;
begin
  for Tries := 1 to 20 do
  begin
    if not Exec(ExpandConstant('{sys}\taskkill.exe'), '/im RustAim.exe', '', SW_HIDE, ewWaitUntilTerminated, Code) then
      Exit;
    if Code <> 0 then
      Exit;
    Sleep(500);
  end;
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
begin
  EndRustAim;
  Result := '';
end;

// RustAim's own Start with Windows setting would point at a missing exe after uninstalling.
// A copy of RustAim somewhere else keeps its setting.
// Presets stay in %APPDATA%\RustAim, so reinstalling keeps them.
procedure CurUninstallStepChanged(Step: TUninstallStep);
var
  Command: String;
begin
  if Step = usUninstall then
    EndRustAim;
  if Step = usPostUninstall then
    if RegQueryStringValue(HKCU, RunKey, 'RustAim', Command) then
      if Pos(Lowercase(ExpandConstant('{app}\RustAim.exe')), Lowercase(Command)) > 0 then
      begin
        RegDeleteValue(HKCU, RunKey, 'RustAim');
        RegDeleteValue(HKCU, ApprovedKey, 'RustAim');
      end;
end;
