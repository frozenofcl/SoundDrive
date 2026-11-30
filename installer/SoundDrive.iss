#ifndef AppVersion
  #define AppVersion "1.2.16"
#endif

[Setup]
AppId={{25071750-3374-491F-845E-EDBA50B3543C}
AppName=SoundDrive
AppVersion={#AppVersion}
AppVerName=SoundDrive {#AppVersion}
AppPublisher=SoundDrive
AppPublisherURL=https://github.com/frozenofcl/SoundDrive
AppSupportURL=https://github.com/frozenofcl/SoundDrive/issues
AppUpdatesURL=https://github.com/frozenofcl/SoundDrive/releases
DefaultDirName={autopf}\SoundDrive
DefaultGroupName=SoundDrive
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
OutputDir=..\dist
OutputBaseFilename=SoundDrive-Setup-{#AppVersion}-x64
SetupIconFile=..\assets\SoundDrive.ico
UninstallDisplayIcon={app}\SoundDrive.exe
UninstallDisplayName=SoundDrive
Compression=lzma2/ultra64
SolidCompression=yes
WizardStyle=modern
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
CloseApplications=yes
RestartApplications=yes
MinVersion=10.0

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked
Name: "startupicon"; Description: "Launch SoundDrive automatically when Windows starts"; GroupDescription: "Additional options:"; Flags: unchecked

[Files]
Source: "..\target\release\SoundDrive.exe"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\SoundDrive\SoundDrive"; Filename: "{app}\SoundDrive.exe"
Name: "{autoprograms}\SoundDrive\Uninstall SoundDrive"; Filename: "{uninstallexe}"
Name: "{autodesktop}\SoundDrive"; Filename: "{app}\SoundDrive.exe"; Tasks: desktopicon

[Registry]
Root: HKA; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "SoundDrive"; ValueData: """{app}\SoundDrive.exe"""; Flags: uninsdeletevalue; Tasks: startupicon

[Run]
Filename: "{app}\SoundDrive.exe"; Description: "{cm:LaunchProgram,SoundDrive}"; Flags: nowait postinstall skipifsilent
