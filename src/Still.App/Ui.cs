using Microsoft.Win32;

namespace Still.App;

/// <summary>The Settings/About colour palette currently in use, exposed as WPF brushes and app resources.</summary>
internal static class Ui
{
    public static UiPalette Palette { get; private set; } = UiPalette.Dark;

    public static Color C(string hex) => (Color)ColorConverter.ConvertFromString(hex);
    public static Brush Solid(string hex) { var b = new SolidColorBrush(C(hex)); b.Freeze(); return b; }

    public static Brush Window => Solid(Palette.Window);
    public static Brush Titlebar => Solid(Palette.Titlebar);
    public static Brush Control => Solid(Palette.Control);
    public static Brush Hover => Solid(Palette.Hover);
    public static Brush Border => Solid(Palette.Border);
    public static Brush Line => Solid(Palette.Line);
    public static Brush Track => Solid(Palette.Track);
    public static Brush Ink => Solid(Palette.Ink);
    public static Brush Muted => Solid(Palette.Muted);
    public static Brush Accent => Solid(Palette.Accent);
    public static Brush OnAccent => Solid(Palette.OnAccent);
    public static Brush Warning => Solid(Palette.Warning);
    public static Brush SelectedTint => Solid(Palette.SelectedTint);

    /// <summary>The flat backdrop behind clock previews, the same in both modes.</summary>
    public static Brush Stage => Solid(UiPalette.Stage);

    public static readonly FontFamily Font = new("Segoe UI Variable Text, Segoe UI");

    /// <summary>A title bar button drawn with Windows' own icon font.</summary>
    public static Button WindowButton(string glyph, string name, Action action)
    {
        var button = new Button
        {
            Content = glyph, FontFamily = new FontFamily("Segoe Fluent Icons, Segoe MDL2 Assets"), FontSize = 10, ToolTip = name,
            Width = 46, Height = 36, Padding = new Thickness(0), VerticalAlignment = VerticalAlignment.Top,
            Background = Brushes.Transparent, BorderThickness = new Thickness(0)
        };
        System.Windows.Automation.AutomationProperties.SetName(button, name);
        button.Click += (_, _) => action();
        return button;
    }

    /// <summary>Windows' "app mode" setting (Settings > Personalisation > Colours).</summary>
    public static bool SystemPrefersLight()
    {
        try
        {
            using var key = Registry.CurrentUser.OpenSubKey(@"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize");
            return key?.GetValue("AppsUseLightTheme") is int value && value != 0;
        }
        catch (Exception e) when (e is System.Security.SecurityException or UnauthorizedAccessException or IOException) { return false; }
    }

    /// <summary>Resolves the preference and updates the shared style resources. Returns true when the palette changed.</summary>
    public static bool Apply(ResourceDictionary resources, string? mode)
    {
        var next = UiPalette.For(mode, SystemPrefersLight());
        bool changed = !ReferenceEquals(next, Palette);
        Palette = next;
        resources["UiWindow"] = Window; resources["UiControl"] = Control; resources["UiHover"] = Hover;
        resources["UiBorder"] = Border; resources["UiInk"] = Ink; resources["UiMuted"] = Muted; resources["UiAccent"] = Accent; resources["UiOnAccent"] = OnAccent; resources["UiTrack"] = Track;
        return changed;
    }
}
