#ifndef AppVersion
  #define AppVersion "0.2.30"
#endif

[Setup]
AppId={{A1503B7E-4C91-4D82-9E15-8C6A2F401503}
AppName=Archipelago
AppVersion={#AppVersion}
AppVerName=Archipelago v{#AppVersion}
AppPublisher=Old Forge Technologies
AppPublisherURL=https://github.com/creativeheadz/archipelago-1503
AppSupportURL=https://github.com/creativeheadz/archipelago-1503/issues
AppUpdatesURL=https://github.com/creativeheadz/archipelago-1503/releases
DefaultDirName={autopf}\Archipelago
DefaultGroupName=Archipelago
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
SetupIconFile=..\..\packaging\archipelago-1503.ico
UninstallDisplayIcon={app}\archipelago-1503.exe
UninstallDisplayName=Archipelago
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
OutputDir=..\..\dist\win-installer
OutputBaseFilename=Archipelago-1503-windows-x86_64-setup

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "..\..\dist\archipelago-1503-windows-x86_64\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs createallsubdirs

[Icons]
Name: "{autoprograms}\Archipelago"; Filename: "{app}\archipelago-1503.exe"; WorkingDir: "{app}"
Name: "{autodesktop}\Archipelago"; Filename: "{app}\archipelago-1503.exe"; WorkingDir: "{app}"; Tasks: desktopicon

[Run]
Filename: "{app}\archipelago-1503.exe"; WorkingDir: "{app}"; Description: "Launch Archipelago"; Flags: nowait postinstall skipifsilent
