; Installs for the current user, so Windows asks for no administrator.
[Setup]
AppId=AgeOfNations
AppName=Age of Nations
AppVersion={#Version}
AppPublisher=Age of Nations contributors
AppPublisherURL=https://github.com/arturodz/ageofnations
SourceDir=..
OutputDir=dist
OutputBaseFilename=AgeOfNations-{#Version}-windows-setup
DefaultDirName={autopf}\Age of Nations
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
LicenseFile=LICENSE
SetupIconFile=packaging\icon.ico
UninstallDisplayIcon={app}\icon.ico
WizardStyle=modern
Compression=lzma2

[Tasks]
Name: desktopicon; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"

; An update must not leave pictures of the version before.
[InstallDelete]
Type: filesandordirs; Name: "{app}\assets"

[Files]
Source: "target\release\ageofnations.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "target\release\server.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "assets\*"; DestDir: "{app}\assets"; Flags: ignoreversion recursesubdirs
Source: "README.md"; DestDir: "{app}"
Source: "LICENSE"; DestDir: "{app}"
Source: "THIRD_PARTY.txt"; DestDir: "{app}"
Source: "packaging\icon.ico"; DestDir: "{app}"

[Icons]
Name: "{autoprograms}\Age of Nations"; Filename: "{app}\ageofnations.exe"; IconFilename: "{app}\icon.ico"
Name: "{autodesktop}\Age of Nations"; Filename: "{app}\ageofnations.exe"; IconFilename: "{app}\icon.ico"; Tasks: desktopicon

[Run]
Filename: "{app}\ageofnations.exe"; Description: "{cm:LaunchProgram,Age of Nations}"; Flags: nowait postinstall skipifsilent
; After an update started from the game.
Filename: "{app}\ageofnations.exe"; Flags: nowait; Check: Relaunch

[Code]
function Relaunch: Boolean;
begin
  Result := ExpandConstant('{param:relaunch|0}') = '1';
end;
