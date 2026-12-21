using System.Text.Json;
using System.Text.RegularExpressions;

namespace Still.Core;

public sealed class Preferences
{
    public static readonly string[] Presets = ["Flip", "Flip Light", "Minimal", "Typography", "Split", "Poster", "Signature", "Midnight", "Arc", "Spaced", "Glass", "Neon", "Neon Poster", "HUD", "Holo", "Terminal"];
    public static readonly string[] Layouts = ["Classic", "Poster", "Script", "Overlay", "Arc", "Split", "Spaced", "Flip"];
    public static readonly string[] Weights = ["Thin", "Light", "Regular", "SemiBold", "Bold"];
    public static readonly string[] Frames = ["None", "Brackets", "Outline"];
    public static readonly string[] Indicators = ["None", "Bar", "Segments", "Dots"];
    public static readonly string[] DateStyles = ["Long", "Short", "ISO", "Numeric"];
    public static readonly string[] WeekdayStyles = ["Full", "Short", "Line"];
    public static readonly string[] CalendarStyles = ["Month", "Week", "Strip"];
    public static readonly string[] CalendarPlacements = ["Below", "Right"];
    public static readonly string[] WeekStarts = ["Regional", "Monday", "Sunday", "Saturday"];

    /// <summary>Text/accent colour pairs offered as one-click palettes.</summary>
    public static readonly (string Name, string Text, string Accent)[] Palettes =
    [
        ("White", "#FFFFFF", "#FFFFFF"), ("Black", "#1C1C1B", "#1C1C1B"), ("Amber", "#F2EFE7", "#E8A92C"),
        ("Sage", "#F5F3ED", "#B6CDBD"), ("Sky", "#FFFFFF", "#8CC4E8"), ("Rose", "#FFFFFF", "#F09AAE"),
        ("Lilac", "#FFFFFF", "#BBA7E0"), ("Red", "#FFFFFF", "#F0645A"),
    ];

    public int Version { get; set; } = 2;
    public string Preset { get; set; } = "Minimal";
    /// <summary>Classic stacks time over date. Poster shows a huge day number with the month, time and a vertical weekday.</summary>
    public string Layout { get; set; } = "Classic";
    /// <summary>Script layout: the handwriting font used for the weekday.</summary>
    public string ScriptFont { get; set; } = "Segoe Script";
    /// <summary>Font for the small date and time lines of the Spaced layout. Empty means the main font.</summary>
    public string DetailFont { get; set; } = "";
    /// <summary>Script layout: horizontal width of the tall day number (1 = the font's natural width).</summary>
    public double Condense { get; set; } = .6;
    public string Font { get; set; } = "Segoe UI Variable Display";
    public string FontWeight { get; set; } = "Light";
    public double FontSize { get; set; } = 80;
    public double LetterSpacing { get; set; }
    public string TextColor { get; set; } = "#F5F3ED";
    public string AccentColor { get; set; } = "#B6CDBD";
    public bool UseAccent { get; set; } = true;
    public string Background { get; set; } = "Transparent";
    public string SurfaceColor { get; set; } = "#111C24";
    public double BackgroundOpacity { get; set; } = .64;
    public double CornerRadius { get; set; } = 22;
    public double Opacity { get; set; } = 1;
    public bool Hour24 { get; set; } = true;
    public bool Seconds { get; set; }
    public bool AmPm { get; set; } = true;
    public bool Weekday { get; set; } = true;
    public string WeekdayStyle { get; set; } = "Full";
    public bool Date { get; set; } = true;
    public string DateStyle { get; set; } = "Long";
    public bool Uppercase { get; set; } = true;
    public string Alignment { get; set; } = "Left";
    public double Scale { get; set; } = 1;

    // Optional effects. All default off so existing settings files keep their look.
    public bool Glow { get; set; }
    public double GlowStrength { get; set; } = .6;
    public bool Scanlines { get; set; }
    public string Frame { get; set; } = "None";
    public string SecondsIndicator { get; set; } = "None";
    public bool BlinkSeparator { get; set; }
    public bool ShowZone { get; set; }
    public string Caption { get; set; } = "";

    public bool Locked { get; set; }
    public bool ClickThrough { get; set; }
    public bool Topmost { get; set; }
    public bool LaunchAtLogin { get; set; }
    public bool Advanced { get; set; }
    public string Template { get; set; } = "{time}\n{weekday} · {date}";
    public SavedPosition? Position { get; set; }
    /// <summary>Settings and About window colours: Dark, Light or System. Kept on this computer; never part of a shared theme.</summary>
    public string UiTheme { get; set; } = "Dark";
    public static readonly string[] UiThemes = ["Dark", "Light", "System"];

    // Optional calendar shown with the clock. Off by default; presets leave it as it is.
    public bool ShowCalendar { get; set; }
    /// <summary>Month: a full month grid. Week: the current week. Strip: every day of the month in one row.</summary>
    public string CalendarStyle { get; set; } = "Month";
    public string CalendarPlacement { get; set; } = "Below";
    public string WeekStart { get; set; } = "Regional";
    public bool WeekNumbers { get; set; }
    public bool DimWeekends { get; set; } = true;
    public bool OtherMonthDays { get; set; } = true;

    // Optional weather panel. Off by default: when on, Still downloads a forecast from Open-Meteo every 15 minutes.
    // The location stays on this computer and is never part of a shared theme.
    public bool ShowWeather { get; set; }
    public string WeatherPlacement { get; set; } = "Below";
    public string WeatherPlace { get; set; } = "Sydney, New South Wales, Australia";
    public double WeatherLatitude { get; set; } = -33.8688;
    public double WeatherLongitude { get; set; } = 151.2093;
    public bool WeatherTonight { get; set; } = true;
    public bool WeatherSun { get; set; } = true;
    /// <summary>Show the location name (e.g. SYDNEY) at the top of the weather panel.</summary>
    public bool WeatherShowPlace { get; set; } = true;

    /// <summary>One plain sentence about a layout, shown under the layout choice in Settings.</summary>
    public static string DescribeLayout(string layout) => layout switch
    {
        "Poster" => "A huge day number with the month across it and the weekday up the side.",
        "Script" => "A tall day number with a handwritten weekday across it and the time below.",
        "Overlay" => "A large see-through time with a handwritten weekday across it and the date below.",
        "Arc" => "Hours over minutes above an arc and a small date. A seconds indicator sweeps the arc.",
        "Split" => "The hour in the accent colour, then minutes with small raised seconds and a compact date.",
        "Spaced" => "A wide, letter-spaced weekday with the full date and the time beneath.",
        "Flip" => "Split-flap tiles with the weekday and date across the top. The tiles follow the background colour.",
        _ => "The time with the weekday and date underneath.",
    };

    /// <summary>Fresh-install appearance.</summary>
    public static Preferences CreateDefault()
    {
        var p = new Preferences();
        p.ApplyPreset("Flip");
        return p;
    }

    public void ApplyPreset(string preset)
    {
        Preset = preset;
        // Shared baseline: each preset below only states what differs.
        Font = "Segoe UI Variable Display"; FontWeight = "Light"; FontSize = 80; LetterSpacing = 0;
        TextColor = "#F5F3ED"; AccentColor = "#A0B1BD"; UseAccent = true;
        Background = "Transparent"; SurfaceColor = "#111C24"; BackgroundOpacity = .64; CornerRadius = 22; Opacity = 1;
        Alignment = "Center"; Scale = 1; Weekday = Date = true; WeekdayStyle = "Full"; DateStyle = "Long"; Uppercase = true;
        Seconds = false; Advanced = false;
        Glow = Scanlines = BlinkSeparator = ShowZone = false; GlowStrength = .6;
        Frame = "None"; SecondsIndicator = "None"; Caption = ""; Layout = "Classic";
        ScriptFont = "Segoe Script"; Condense = .6; DetailFont = "";
        switch (preset)
        {
            case "Flip":
            case "Flip Light":
                // Split-flap tiles in a tray, with the weekday and date across the top.
                // The panel is the surface colour; tiles, tray and hinges are derived from it.
                bool light = preset == "Flip Light";
                Layout = "Flip"; Font = "Bahnschrift"; FontWeight = "SemiBold"; Alignment = "Left";
                TextColor = light ? "#161616" : "#F2EFE7"; AccentColor = light ? "#C3871A" : "#E8A92C";
                Background = "Solid"; SurfaceColor = light ? "#F3F1EC" : "#19191B"; BackgroundOpacity = 1; CornerRadius = 20;
                WeekdayStyle = "Full"; DateStyle = "Short";
                break;
            case "Spaced":
                // A wide, letter-spaced weekday over the date and a dashed time line, all centred.
                // Anurati when installed (it is free for personal use, so it is not bundled); otherwise the bundled Michroma.
                Layout = "Spaced"; Font = "Anurati"; FontWeight = "Regular"; DetailFont = "Quicksand"; TextColor = "#F6F2FF"; AccentColor = "#E9C3D2";
                Seconds = true; Alignment = "Center";
                break;
            case "Split":
                // A flat translucent panel: bold accent hour, white minutes with superscript seconds, 2026-NOV-18 beneath.
                Layout = "Split"; FontWeight = "Regular"; TextColor = "#FFFFFF"; AccentColor = "#F0645A";
                Background = "Solid"; SurfaceColor = "#0E1A22"; BackgroundOpacity = .55; CornerRadius = 3;
                Seconds = true; Weekday = false; Alignment = "Center";
                break;
            case "Midnight":
                Layout = "Overlay"; Font = "Bahnschrift"; FontWeight = "Regular"; TextColor = "#E6E6E6"; AccentColor = "#FFFFFF";
                Condense = .62; Alignment = "Center";
                break;
            case "Arc":
                Layout = "Arc"; FontWeight = "Regular"; FontSize = 80; TextColor = "#FFFFFF"; AccentColor = "#6FC3C3";
                Alignment = "Center";
                break;
            case "Signature":
                Layout = "Script"; Font = "Bahnschrift"; FontWeight = "Regular"; TextColor = "#FFFFFF"; AccentColor = "#4F7DF3";
                Alignment = "Left";
                break;
            case "Poster":
                Layout = "Poster"; Font = "Bahnschrift"; FontWeight = "Bold"; TextColor = "#FFFFFF"; AccentColor = "#8496A5";
                Alignment = "Left";
                break;
            case "Neon Poster":
                Layout = "Poster"; Font = "Bahnschrift"; FontWeight = "Bold"; TextColor = "#FFFFFF"; AccentColor = "#B84A78";
                Alignment = "Left";
                break;
            case "Typography":
                FontSize = 96; Background = "Solid"; BackgroundOpacity = 1; WeekdayStyle = "Line";
                break;
            case "Glass":
                Background = "Card"; TextColor = "#FFFFFF"; WeekdayStyle = "Short"; DateStyle = "Short";
                break;
            case "Neon":
                TextColor = "#FFFFFF"; AccentColor = "#6CC7D6"; FontWeight = "Thin"; LetterSpacing = 2;
                Seconds = true; SecondsIndicator = "Bar"; BlinkSeparator = true;
                WeekdayStyle = "Short"; DateStyle = "ISO";
                break;
            case "HUD":
                Font = "Bahnschrift"; TextColor = "#F2F4F5"; AccentColor = "#6CC7D6";
                Background = "Card"; SurfaceColor = "#1B2023"; BackgroundOpacity = .85; CornerRadius = 4;
                Frame = "Brackets"; Seconds = true;
                SecondsIndicator = "Segments"; ShowZone = true; WeekdayStyle = "Short"; DateStyle = "ISO";
                Alignment = "Left";
                break;
            case "Holo":
                TextColor = "#FFFFFF"; AccentColor = "#BBA7E0"; FontWeight = "Regular";
                Background = "Card"; SurfaceColor = "#26232E"; BackgroundOpacity = .85; CornerRadius = 28;
                Frame = "Outline"; SecondsIndicator = "Dots"; WeekdayStyle = "Short"; DateStyle = "Short";
                break;
            case "Terminal":
                Font = "Cascadia Mono"; FontWeight = "Regular"; FontSize = 72; TextColor = "#CFE8D5"; AccentColor = "#6FBF86";
                Background = "Solid"; SurfaceColor = "#141A16"; BackgroundOpacity = 1; CornerRadius = 6;
                Seconds = true; BlinkSeparator = true;
                WeekdayStyle = "Short"; DateStyle = "ISO"; Alignment = "Left";
                break;
        }
    }

    public void Normalize()
    {
        Version = 2;
        if (!Presets.Contains(Preset)) Preset = "Minimal";
        if (!Layouts.Contains(Layout)) Layout = "Classic";
        if (string.IsNullOrWhiteSpace(ScriptFont) || ScriptFont.Length > 150) ScriptFont = "Segoe Script";
        DetailFont = (DetailFont ?? "").Trim();
        if (DetailFont.Length > 150) DetailFont = "";
        Condense = Limit(Condense, .35, 1, .6);
        if (string.IsNullOrWhiteSpace(Font) || Font.Length > 150) Font = "Segoe UI Variable Display";
        if (!Weights.Contains(FontWeight)) FontWeight = "Light";
        FontSize = Limit(FontSize, 32, 160, 80);
        LetterSpacing = Limit(LetterSpacing, -4, 24, 0);
        Scale = Limit(Scale, .5, 2, 1);
        BackgroundOpacity = Limit(BackgroundOpacity, .1, 1, .64);
        CornerRadius = Limit(CornerRadius, 0, 48, 22);
        Opacity = Limit(Opacity, .2, 1, 1);
        GlowStrength = Limit(GlowStrength, .1, 1, .6);
        if (!IsColor(TextColor)) TextColor = "#F5F3ED";
        if (!IsColor(AccentColor)) AccentColor = "#A0B1BD";
        if (!IsColor(SurfaceColor)) SurfaceColor = "#111C24";
        if (Background is not ("Transparent" or "Card" or "Solid")) Background = "Transparent";
        if (Alignment is not ("Left" or "Center" or "Right")) Alignment = "Left";
        if (!Frames.Contains(Frame)) Frame = "None";
        if (!Indicators.Contains(SecondsIndicator)) SecondsIndicator = "None";
        if (!DateStyles.Contains(DateStyle)) DateStyle = "Long";
        if (!WeekdayStyles.Contains(WeekdayStyle)) WeekdayStyle = "Full";
        if (!CalendarStyles.Contains(CalendarStyle)) CalendarStyle = "Month";
        if (!CalendarPlacements.Contains(CalendarPlacement)) CalendarPlacement = "Below";
        if (!WeekStarts.Contains(WeekStart)) WeekStart = "Regional";
        Caption = (Caption ?? "").Replace("\r", "").Replace("\n", " ");
        if (Caption.Length > 40) Caption = Caption[..40];
        if (TemplateFormatter.Validate(Template) != null) Template = "{time}\n{weekday} · {date}";
        if (Position is { } p && (!double.IsFinite(p.OffsetX) || !double.IsFinite(p.OffsetY))) Position = null;
        if (!UiThemes.Contains(UiTheme)) UiTheme = "Dark";
        if (!CalendarPlacements.Contains(WeatherPlacement)) WeatherPlacement = "Below";
        if (!double.IsFinite(WeatherLatitude) || !double.IsFinite(WeatherLongitude) || Math.Abs(WeatherLatitude) > 90 || Math.Abs(WeatherLongitude) > 180)
        { WeatherLatitude = -33.8688; WeatherLongitude = 151.2093; WeatherPlace = "Sydney, New South Wales, Australia"; }
        WeatherPlace = (WeatherPlace ?? "").Replace("\r", "").Replace("\n", " ").Trim();
        if (WeatherPlace.Length == 0) WeatherPlace = "Your location";
        if (WeatherPlace.Length > 80) WeatherPlace = WeatherPlace[..80];
        if (!Locked) ClickThrough = false;
    }

    // ---- Theme sharing: appearance only, never position or desktop behaviour. ----
    private const string ThemePrefix = "still-theme:";

    public string ExportTheme()
    {
        var copy = (Preferences)MemberwiseClone();
        copy.Position = null; copy.Locked = copy.ClickThrough = copy.Topmost = copy.LaunchAtLogin = false;
        // Never share where the user lives: the weather location is replaced with the default.
        var fresh = new Preferences();
        copy.WeatherPlace = fresh.WeatherPlace; copy.WeatherLatitude = fresh.WeatherLatitude; copy.WeatherLongitude = fresh.WeatherLongitude;
        return ThemePrefix + JsonSerializer.Serialize(copy);
    }

    /// <summary>Applies a theme exported by <see cref="ExportTheme"/>. Returns an error message, or null on success.</summary>
    public string? ImportTheme(string? text)
    {
        text = text?.Trim();
        if (string.IsNullOrEmpty(text) || !text.StartsWith(ThemePrefix, StringComparison.Ordinal)) return "The clipboard does not contain a Still theme.";
        if (text.Length > 16 * 1024) return "That theme is too large.";
        Preferences? theme;
        try { theme = JsonSerializer.Deserialize<Preferences>(text[ThemePrefix.Length..]); }
        catch (JsonException) { return "That theme could not be read."; }
        if (theme == null) return "That theme could not be read.";
        // Desktop behaviour and placement always stay with this computer.
        theme.Position = Position; theme.Locked = Locked; theme.ClickThrough = ClickThrough;
        theme.Topmost = Topmost; theme.LaunchAtLogin = LaunchAtLogin; theme.UiTheme = UiTheme;
        // Weather on/off and its location are this computer's choice too.
        theme.ShowWeather = ShowWeather; theme.WeatherPlace = WeatherPlace; theme.WeatherLatitude = WeatherLatitude; theme.WeatherLongitude = WeatherLongitude;
        theme.Normalize();
        foreach (var property in typeof(Preferences).GetProperties())
            if (property.CanWrite) property.SetValue(this, property.GetValue(theme));
        return null;
    }

    public static bool IsColor(string? value) => value != null && Regex.IsMatch(value, "^#[0-9a-fA-F]{6}$");

    /// <summary>
    /// Reads a typed hex colour: "#FF2BD6", "ff2bd6", "#F2D" or "F2D", with surrounding spaces allowed.
    /// Returns the normalized "#RRGGBB" form, or null if the text is not a colour.
    /// </summary>
    public static string? ParseHexColor(string? text)
    {
        string value = (text ?? "").Trim().TrimStart('#');
        if (!Regex.IsMatch(value, "^([0-9a-fA-F]{3}|[0-9a-fA-F]{6})$")) return null;
        if (value.Length == 3) value = string.Concat(value.Select(c => $"{c}{c}"));
        return "#" + value.ToUpperInvariant();
    }
    private static double Limit(double value, double min, double max, double fallback) =>
        double.IsFinite(value) ? Math.Clamp(value, min, max) : fallback;
}
