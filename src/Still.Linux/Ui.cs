using Avalonia.Platform;
using Avalonia.Styling;

namespace Still.Linux;

/// <summary>The Settings/About colour palette currently in use, as Avalonia brushes and app resources.</summary>
internal static class Ui
{
    public static UiPalette Palette { get; private set; } = UiPalette.Dark;

    public static IBrush Solid(string hex) => new ImmutableSolidColorBrush(Color.Parse(hex));
    public static IBrush Window => Solid(Palette.Window);
    public static IBrush Titlebar => Solid(Palette.Titlebar);
    public static IBrush Control => Solid(Palette.Control);
    public static IBrush Line => Solid(Palette.Line);
    public static IBrush Ink => Solid(Palette.Ink);
    public static IBrush Muted => Solid(Palette.Muted);
    public static IBrush Accent => Solid(Palette.Accent);
    public static IBrush OnAccent => Solid(Palette.OnAccent);
    public static IBrush Warning => Solid(Palette.Warning);
    public static IBrush SelectedTint => Solid(Palette.SelectedTint);
    public static IBrush Border => Solid(Palette.Border);

    /// <summary>The flat backdrop behind clock previews, the same in both modes.</summary>
    public static IBrush Stage => Solid(UiPalette.Stage);

    /// <summary>The desktop's light/dark preference (GNOME, KDE and others report it through Avalonia).</summary>
    public static bool SystemPrefersLight() =>
        Application.Current?.PlatformSettings?.GetColorValues().ThemeVariant == PlatformThemeVariant.Light;

    /// <summary>Resolves the preference and updates shared resources and Fluent's theme. Returns true when the palette changed.</summary>
    public static bool Apply(Application app, string? mode)
    {
        var next = UiPalette.For(mode, SystemPrefersLight());
        bool changed = !ReferenceEquals(next, Palette);
        Palette = next;
        app.RequestedThemeVariant = next.IsLight ? ThemeVariant.Light : ThemeVariant.Dark;
        var r = app.Resources;
        r["UiWindow"] = Window; r["UiControl"] = Control; r["UiHover"] = Solid(Palette.Hover); r["UiBorder"] = Border;
        r["UiInk"] = Ink; r["UiMuted"] = Muted; r["UiAccent"] = Accent; r["UiOnAccent"] = OnAccent;
        return changed;
    }
}
