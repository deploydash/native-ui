param([Parameter(Mandatory)][string]$Executable)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes

function Find-ById($root, $id, $name) {
    $condition = New-Object Windows.Automation.PropertyCondition(
        [Windows.Automation.AutomationElement]::AutomationIdProperty, $id
    )
    $until = (Get-Date).AddSeconds(12)
    do {
        $matches = $root.FindAll([Windows.Automation.TreeScope]::Descendants, $condition)
        if ($matches.Count -gt 1) { throw "Duplicate accessibility identifier $id." }
        if ($matches.Count -eq 1 -and $matches[0].Current.Name -eq $name) {
            return $matches[0]
        }
        Start-Sleep -Milliseconds 150
    } until ((Get-Date) -ge $until)
    $actual = if ($matches.Count -eq 1) { $matches[0].Current.Name } else { '<missing>' }
    throw "Expected accessible name '$name' for $id, found '$actual'."
}

function Wait-Until($check, $message) {
    $until = (Get-Date).AddSeconds(12)
    do {
        if (& $check) { return }
        Start-Sleep -Milliseconds 150
    } until ((Get-Date) -ge $until)
    throw $message
}

function Assert-Progress($app, $expected) {
    Wait-Until {
        $indicator = Find-ById $app 'Settings.SavedFields' 'Saved fields'
        if ($indicator.Current.ControlType -ne [Windows.Automation.ControlType]::ProgressBar) {
            throw 'Saved fields must use a native progress bar.'
        }
        $value = $indicator.GetCurrentPattern([Windows.Automation.RangeValuePattern]::Pattern)
        $value.Current.Value -eq $expected
    } "Saved fields did not reach $expected percent."
}

function Select-Compact($app, $picker, $processId) {
    $menu = $picker.GetCurrentPattern([Windows.Automation.ExpandCollapsePattern]::Pattern)
    $menu.Expand()
    $name = New-Object Windows.Automation.PropertyCondition(
        [Windows.Automation.AutomationElement]::NameProperty, 'Compact'
    )
    $control = New-Object Windows.Automation.PropertyCondition(
        [Windows.Automation.AutomationElement]::ControlTypeProperty, [Windows.Automation.ControlType]::ListItem
    )
    $process = New-Object Windows.Automation.PropertyCondition(
        [Windows.Automation.AutomationElement]::ProcessIdProperty, $processId
    )
    $conditions = New-Object Windows.Automation.AndCondition($name,$control,$process)
    $until = (Get-Date).AddSeconds(12)
    do {
        $compact = $app.FindFirst([Windows.Automation.TreeScope]::Descendants, $conditions)
        if (!$compact) {
            $desktop = [Windows.Automation.AutomationElement]::RootElement
            $compact = $desktop.FindFirst([Windows.Automation.TreeScope]::Descendants, $conditions)
        }
        if ($compact) {
            $compact.GetCurrentPattern([Windows.Automation.SelectionItemPattern]::Pattern).Select()
            if ($menu.Current.ExpandCollapseState -eq [Windows.Automation.ExpandCollapseState]::Expanded) {
                $menu.Collapse()
            }
            return
        }
        Start-Sleep -Milliseconds 150
    } until ((Get-Date) -ge $until)
    throw 'The native picker did not expose the Compact option.'
}

function Exercise-Form($app, $processId) {
    $save = Find-ById $app 'Settings.Save' 'Save settings'
    if ($save.Current.ControlType -ne [Windows.Automation.ControlType]::Button -or $save.Current.IsEnabled) {
        throw 'Save settings should start as a disabled native button.'
    }
    Assert-Progress $app 100

    $field = Find-ById $app 'Settings.ProfileName' 'Profile name'
    if ($field.Current.ControlType -ne [Windows.Automation.ControlType]::Edit) {
        throw 'Profile name is missing a native editor.'
    }
    $editor = $field.GetCurrentPattern([Windows.Automation.ValuePattern]::Pattern)
    if ($editor.Current.Value -ne 'Reader') { throw 'Unexpected initial profile name.' }
    $editor.SetValue('River Reader')
    Assert-Progress $app 87

    $toggle = Find-ById $app 'Settings.LineWrapping' 'Line wrapping'
    $switch = $toggle.GetCurrentPattern([Windows.Automation.TogglePattern]::Pattern)
    if ($switch.Current.ToggleState -ne [Windows.Automation.ToggleState]::Off) {
        throw 'Line wrapping should start off.'
    }
    $switch.Toggle()
    Assert-Progress $app 75
    if ($switch.Current.ToggleState -ne [Windows.Automation.ToggleState]::On) {
        throw 'Line wrapping did not switch on.'
    }

    $picker = Find-ById $app 'Settings.PageDensity' 'Page density'
    if ($picker.Current.ControlType -ne [Windows.Automation.ControlType]::ComboBox) {
        throw 'Page density is missing a native combo box.'
    }
    Select-Compact $app $picker $processId
    Assert-Progress $app 62

    $save = Find-ById $app 'Settings.Save' 'Save settings'
    if (!$save.Current.IsEnabled) { throw 'Save settings did not enable after editing.' }
    $save.GetCurrentPattern([Windows.Automation.InvokePattern]::Pattern).Invoke()
    $separator = [char]0x00b7
    $null = Find-ById $app 'Settings.SavedProfile' "River Reader $separator Compact $separator Line wrapping on"
    Assert-Progress $app 100
    if ((Find-ById $app 'Settings.Save' 'Save settings').Current.IsEnabled) {
        throw 'Save settings did not disable after applying changes.'
    }
    Write-Output 'UI Automation edited the text field, switched line wrapping on, selected Compact, and saved the resulting profile.'
}

function Find-NamedControl($root, $name, $type) {
    $nameCondition = New-Object Windows.Automation.PropertyCondition(
        [Windows.Automation.AutomationElement]::NameProperty, $name
    )
    $typeCondition = New-Object Windows.Automation.PropertyCondition(
        [Windows.Automation.AutomationElement]::ControlTypeProperty, $type
    )
    $root.FindFirst([Windows.Automation.TreeScope]::Descendants,
        (New-Object Windows.Automation.AndCondition($nameCondition,$typeCondition)))
}

function Exercise-Advanced($app) {
    $tab = Find-ById $app 'Settings.Tab.Advanced' 'Advanced'
    if ($tab.Current.ControlType -ne [Windows.Automation.ControlType]::TabItem) {
        throw 'Advanced must be a native tab.'
    }
    $tab.GetCurrentPattern([Windows.Automation.SelectionItemPattern]::Pattern).Select()

    $check = Find-ById $app 'Settings.HighlightLine' 'Highlight the current line'
    if ($check.Current.ControlType -ne [Windows.Automation.ControlType]::CheckBox) {
        throw 'Missing the native checkbox.'
    }
    $toggle = $check.GetCurrentPattern([Windows.Automation.TogglePattern]::Pattern)
    $toggle.Toggle()

    $slider = Find-ById $app 'Settings.FontSize' 'Text size'
    if ($slider.Current.ControlType -ne [Windows.Automation.ControlType]::Slider) {
        throw 'Missing the native slider.'
    }
    $slider.GetCurrentPattern([Windows.Automation.RangeValuePattern]::Pattern).SetValue(22)

    $stepper = Find-ById $app 'Settings.ParagraphSpacing' 'Paragraph spacing'
    $range = $null
    if ($stepper.TryGetCurrentPattern([Windows.Automation.RangeValuePattern]::Pattern, [ref]$range)) {
        $range.SetValue(10)
    } else {
        $editType = New-Object Windows.Automation.PropertyCondition(
            [Windows.Automation.AutomationElement]::ControlTypeProperty, [Windows.Automation.ControlType]::Edit
        )
        $inside = $stepper.FindFirst([Windows.Automation.TreeScope]::Descendants, $editType)
        if (!$inside) { throw 'Missing the native number editor.' }
        $inside.SetFocus()
        $inside.GetCurrentPattern([Windows.Automation.ValuePattern]::Pattern).SetValue('10')
        (New-Object -ComObject WScript.Shell).SendKeys('{ENTER}')
    }

    $group = Find-ById $app 'Settings.Alignment' 'Text alignment'
    $centered = Find-NamedControl $group 'Centered' ([Windows.Automation.ControlType]::RadioButton)
    if (!$centered) { throw 'Missing the native Centered radio button.' }
    $centered.GetCurrentPattern([Windows.Automation.SelectionItemPattern]::Pattern).Select()

    $details = Find-ById $app 'Settings.Details' 'Preview details'
    $disclosure = $details.GetCurrentPattern([Windows.Automation.ExpandCollapsePattern]::Pattern)
    $disclosure.Expand()
    $notes = Find-ById $app 'Settings.Notes' 'Reading notes'
    $notes.GetCurrentPattern([Windows.Automation.ValuePattern]::Pattern).SetValue("Line one`r`nLine two")

    $password = Find-ById $app 'Settings.SamplePassphrase' 'Sample passphrase'
    if (!$password.Current.IsPassword) { throw 'Sample passphrase is missing secure text semantics.' }
    $password.SetFocus()
    (New-Object -ComObject WScript.Shell).SendKeys('sample only')
    $null = Find-ById $app 'Settings.PassphraseStatus' 'Sample passphrase entered'

    $save = Find-ById $app 'Settings.Save' 'Save settings'
    $save.GetCurrentPattern([Windows.Automation.InvokePattern]::Pattern).Invoke()
    $dot = [char]0x00b7
    $null = Find-ById $app 'Settings.AdvancedSaved' "22 pt $dot 10 px $dot Centered $dot Highlight on $dot 2 note lines"
    Assert-Progress $app 100
    $disclosure.Collapse()
    Write-Output 'UI Automation changed the native advanced controls and saved the expected settings.'
}

function Find-ChildType($parent, $type) {
    $condition = New-Object Windows.Automation.PropertyCondition(
        [Windows.Automation.AutomationElement]::ControlTypeProperty, $type
    )
    $parent.FindFirst([Windows.Automation.TreeScope]::Descendants, $condition)
}

function Exercise-Profiles($app) {
    $tab = Find-ById $app 'Settings.Tab.Profiles' 'Profiles'
    $tab.GetCurrentPattern([Windows.Automation.SelectionItemPattern]::Pattern).Select()
    $null = Find-ById $app 'Settings.ProfileMatches' '3 matching profiles'

    $search = Find-ById $app 'Settings.ProfileSearch' 'Search profiles'
    if ($search.Current.ControlType -ne [Windows.Automation.ControlType]::Edit) {
        $search = Find-ChildType $search ([Windows.Automation.ControlType]::Edit)
    }
    if (!$search) { throw 'The native search control does not expose its editor.' }
    $editor = $search.GetCurrentPattern([Windows.Automation.ValuePattern]::Pattern)
    $editor.SetValue('  research  ')
    $null = Find-ById $app 'Settings.ProfileMatches' '1 matching profile'

    $list = Find-ById $app 'Settings.ProfileList' 'Reading profiles'
    if ($list.Current.ControlType -ne [Windows.Automation.ControlType]::List) {
        throw 'Reading profiles must be a native list.'
    }
    $label = Find-ById $list 'Settings.Profile.Research' 'Research Notes'
    $walker = [Windows.Automation.TreeWalker]::RawViewWalker
    $item = $label
    while ($item -and $item.Current.ControlType -ne [Windows.Automation.ControlType]::ListItem) {
        $item = $walker.GetParent($item)
    }
    if (!$item) { throw 'Research Notes is missing a native list item.' }
    $item.GetCurrentPattern([Windows.Automation.SelectionItemPattern]::Pattern).Select()
    $null = Find-ById $app 'Settings.ProfileSelection' 'Selected profile: Research Notes'
    $editor.SetValue('not a profile')
    $null = Find-ById $app 'Settings.ProfileMatches' 'No matching profiles'
    $editor.SetValue('')
    $null = Find-ById $app 'Settings.ProfileMatches' '3 matching profiles'
    $null = Find-ById $app 'Settings.ProfileSelection' 'Selected profile: Research Notes'

    $menu = Find-ById $app 'Settings.ProfileActions' 'Profile actions'
    $expand = $null
    if ($menu.TryGetCurrentPattern([Windows.Automation.ExpandCollapsePattern]::Pattern, [ref]$expand)) {
        $expand.Expand()
    } else {
        $menu.GetCurrentPattern([Windows.Automation.InvokePattern]::Pattern).Invoke()
    }
    $type = [Windows.Automation.ControlType]::MenuItem
    Wait-Until { Find-NamedControl $app 'Show profile help' $type } 'The native profile menu did not open.'
    $disabled = Find-NamedControl $app 'Import profile' $type
    if (!$disabled -or $disabled.Current.IsEnabled) { throw 'Import profile must be a disabled menu item.' }
    $help = Find-NamedControl $app 'Show profile help' $type
    $help.GetCurrentPattern([Windows.Automation.InvokePattern]::Pattern).Invoke()
    $null = Find-ById $app 'Settings.ProfileHelp' 'Choose a profile to preview its reading preferences.'
    Write-Output 'UI Automation filtered the native list, selected Research Notes, and invoked the native profile menu.'
}

$process = Start-Process (Resolve-Path -LiteralPath $Executable).Path -PassThru
try {
    $until = (Get-Date).AddSeconds(20)
    do {
        Start-Sleep -Milliseconds 180
        $process.Refresh()
        if ($process.HasExited) { throw 'Reading Settings exited before opening a window.' }
    } until ($process.MainWindowHandle -ne [IntPtr]::Zero -or (Get-Date) -ge $until)
    if ($process.MainWindowHandle -eq [IntPtr]::Zero) { throw 'Reading Settings window did not open.' }
    $app = [Windows.Automation.AutomationElement]::FromHandle($process.MainWindowHandle)
    Exercise-Form $app $process.Id
    Exercise-Advanced $app
    Exercise-Profiles $app
} finally {
    if (!$process.HasExited) { $null = $process.CloseMainWindow() }
}
