namespace Still.Core;

/// <summary>
/// Colours for the Settings and About windows (not the clock itself). Values are #RRGGBB or #AARRGGBB.
/// Neutral greys with one accent, the amber of the Flip clock's weekday.
/// </summary>
public sealed record UiPalette(
    bool IsLight,
    string Window, string Titlebar, string Control, string Hover, string Border, string Line,
    string Ink, string Muted, string Accent, string OnAccent, string Warning, string SelectedTint, string Track)
{
    /// <summary>The flat backdrop behind clock previews, in both modes. It stands in for a wallpaper.</summary>
    public const string Stage = "#4A4E51";

    public static readonly UiPalette Dark = new(false,
        Window: "#1B1B1B", Titlebar: "#222222", Control: "#2A2A2A", Hover: "#353535", Border: "#4A4A4A", Line: "#303030",
        Ink: "#F1F1F0", Muted: "#A8A8A5", Accent: "#E8A92C", OnAccent: "#1B1B1B", Warning: "#FF8F80",
        SelectedTint: "#353535", Track: "#6E6E6E");

    // Accent is a deeper amber so text and focus rings keep at least 4.5:1 contrast on white.
    public static readonly UiPalette Light = new(true,
        Window: "#FAFAFA", Titlebar: "#F0F0F0", Control: "#FFFFFF", Hover: "#E6E6E6", Border: "#BDBDBD", Line: "#DEDEDE",
        Ink: "#1C1C1C", Muted: "#5C5C5C", Accent: "#8A5A00", OnAccent: "#FFFFFF", Warning: "#B3261E",
        SelectedTint: "#DEDEDE", Track: "#8A8A8A");

    /// <summary>Resolves a <see cref="Preferences.UiTheme"/> value; System follows the platform's light/dark setting.</summary>
    public static UiPalette For(string? mode, bool systemPrefersLight) => mode switch
    {
        "Light" => Light,
        "System" => systemPrefersLight ? Light : Dark,
        _ => Dark,
    };
}
