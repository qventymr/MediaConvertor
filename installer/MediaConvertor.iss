#ifndef AppVersion
  #error Build this script with scripts/build-installer.ps1.
#endif

[Setup]
AppId={{08F5F2D8-E19C-4753-84DD-18EE81C25FEA}
AppName=MediaConvertor
AppVersion={#AppVersion}
AppVerName=MediaConvertor {#AppVersion}
AppPublisher=MediaConvertor
VersionInfoDescription=MediaConvertor Installer
DefaultDirName={localappdata}\Programs\MediaConvertor
DefaultGroupName=MediaConvertor
DisableDirPage=no
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
SetupArchitecture=x64
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
WizardStyle=modern dynamic
SetupIconFile={#RepoDir}\assets\mediaconvertor.ico
UninstallDisplayIcon={app}\mediaconvertor.exe
OutputBaseFilename=MediaConvertor-{#AppVersion}-Setup-x64
Compression=lzma2/normal
SolidCompression=yes
LZMANumBlockThreads=4
CloseApplications=no
RestartApplications=no
SetupMutex=MediaConvertorSetup
UninstallDisplayName=MediaConvertor {#AppVersion}

[Languages]
Name: russian; MessagesFile: "compiler:Languages\Russian.isl"
Name: english; MessagesFile: "compiler:Default.isl"

[CustomMessages]
russian.ExplorerMenu=Добавить «Конвертировать в MediaConvertor…» в меню Проводника
english.ExplorerMenu=Add "Convert with MediaConvertor…" to the Explorer context menu
russian.MenuGroup=Проводник:
english.MenuGroup=File Explorer:
russian.MenuError=Не удалось настроить меню Проводника. Код ошибки: %1.
english.MenuError=Could not configure the Explorer context menu. Error code: %1.
russian.FinishedLabel=MediaConvertor установлен.%n%nДля конвертации нажмите правой кнопкой на файл и выберите «Конвертировать в MediaConvertor…». В Windows 11 этот пункт находится в «Показать дополнительные параметры» (Shift+F10). Результат сохраняется рядом с исходным файлом.
english.FinishedLabel=MediaConvertor is installed.%n%nRight-click a file and choose "Convert with MediaConvertor…". On Windows 11, use "Show more options" (Shift+F10). The result is saved next to the source file.

[Tasks]
Name: explorermenu; Description: "{cm:ExplorerMenu}"; GroupDescription: "{cm:MenuGroup}"
Name: desktopicon; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "{#SourceDir}\*"; DestDir: "{app}"; Excludes: "\mediaconvertor_core.dll,\mediaconvertor_shell_*.dll,\SHA256SUMS.txt"; Flags: ignoreversion recursesubdirs createallsubdirs sortfilesbyextension
Source: "{#SourceDir}\mediaconvertor_shell_{#AppVersion}.dll"; DestDir: "{app}"; Flags: ignoreversion; Check: ShellFileNeedsUpdate
Source: "{#PayloadManifest}"; DestDir: "{app}"; DestName: "SHA256SUMS.txt"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\MediaConvertor"; Filename: "{app}\mediaconvertor.exe"; WorkingDir: "{app}"
Name: "{autodesktop}\MediaConvertor"; Filename: "{app}\mediaconvertor.exe"; WorkingDir: "{app}"; Tasks: desktopicon

[Run]
Filename: "{app}\mediaconvertor.exe"; Description: "{cm:LaunchProgram,MediaConvertor}"; Flags: nowait postinstall skipifsilent unchecked

[Code]
function OwnsExplorerMenu: Boolean;
var
  ServerPath: String;
begin
  Result := RegQueryStringValue(HKCU,
    'Software\Classes\CLSID\{#ShellClassId}\InprocServer32', '', ServerPath);
  if Result then
    Result := CompareText(RemoveBackslashUnlessRoot(ExtractFileDir(ServerPath)),
      RemoveBackslashUnlessRoot(ExpandConstant('{app}'))) = 0;
end;

function ShellFileNeedsUpdate: Boolean;
var
  Filename: String;
begin
  Filename := ExpandConstant('{app}\mediaconvertor_shell_{#AppVersion}.dll');
  Result := True;
  if FileExists(Filename) then begin
    try
      Result := CompareText(GetSHA256OfFile(Filename), '{#ShellHash}') <> 0;
    except
      Log('Could not compare the existing Explorer handler; attempting replacement.');
    end;
  end;
end;

procedure ConfigureExplorerMenu(const Parameters: String);
var
  ExitCode: Integer;
begin
  if not Exec(ExpandConstant('{app}\mc-console.exe'), Parameters,
    ExpandConstant('{app}'), SW_HIDE, ewWaitUntilTerminated, ExitCode) then
    RaiseException(FmtMessage(CustomMessage('MenuError'), [IntToStr(ExitCode)]));
  if ExitCode <> 0 then
    RaiseException(FmtMessage(CustomMessage('MenuError'), [IntToStr(ExitCode)]));
end;

procedure CurStepChanged(CurStep: TSetupStep);
begin
  if CurStep = ssPostInstall then begin
    if WizardIsTaskSelected('explorermenu') then
      ConfigureExplorerMenu('install-menu --exe "' +
        ExpandConstant('{app}\mediaconvertor.exe') + '"')
    else if OwnsExplorerMenu then
      ConfigureExplorerMenu('uninstall-menu');
  end;
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  if (CurUninstallStep = usUninstall) and OwnsExplorerMenu then
    ConfigureExplorerMenu('uninstall-menu');
end;

procedure CurPageChanged(CurPageID: Integer);
begin
  if (CurPageID = wpFinished) and WizardIsTaskSelected('explorermenu') then
    WizardForm.FinishedLabel.Caption := CustomMessage('FinishedLabel');
end;
