<#
.SYNOPSIS
Sets the screen-shape lines of ultrawide\uw-options.ini. Used by _aspect.cmd.
.DESCRIPTION
Changes only res_x, res_y and auto_res, and keeps borderless_fullscreen empty
(a value there makes the picture flicker white, because the game already
letterboxes itself). Every other line, such as hud_scale or fov_scale, is kept.
If the file does not exist yet, it starts from uw-options.default.ini, the same
text mad-albos.exe writes on its first start.
#>
param(
    [Parameter(Mandatory)][string]$Ini,
    [Parameter(Mandatory)][string]$Template,
    [string]$ResX = '',
    [string]$ResY = '',
    [Parameter(Mandatory)][ValidateSet('true', 'false')][string]$AutoRes
)
$ErrorActionPreference = 'Stop'

$text = if (Test-Path -LiteralPath $Ini -PathType Leaf) {
    [IO.File]::ReadAllText($Ini)
} else {
    [IO.File]::ReadAllText($Template)
}
$newline = if ($text.Contains("`r`n")) { "`r`n" } else { "`n" }

$values = [ordered]@{
    'auto_res' = $AutoRes
    'res_x' = $ResX.Trim()
    'res_y' = $ResY.Trim()
    'borderless_fullscreen' = ''
}
foreach ($key in $values.Keys) {
    $line = if ($values[$key]) { "$key = $($values[$key])" } else { "$key =" }
    $pattern = '(?m)^[ \t]*' + [regex]::Escape($key) + '[ \t]*=[^\r\n]*'
    if ([regex]::IsMatch($text, $pattern)) {
        $text = [regex]::Replace($text, $pattern, $line.Replace('$', '$$'))
    } else {
        if (-not $text.EndsWith("`n")) { $text += $newline }
        $text += $line + $newline
    }
}

$dir = Split-Path -Parent $Ini
[IO.Directory]::CreateDirectory($dir) | Out-Null
[IO.File]::WriteAllText($Ini, $text, (New-Object Text.UTF8Encoding($false)))
