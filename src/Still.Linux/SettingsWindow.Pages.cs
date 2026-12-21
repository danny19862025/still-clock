using Avalonia.Automation;
using Avalonia.Input.Platform;
using Avalonia.Layout;
using Avalonia.Threading;

namespace Still.Linux;

public sealed partial class SettingsWindow
{
    private void ThemePage()
    {
        Section("Presets");
        var gallery = Gallery(3);
        var sample = DateTime.Now;
        foreach (var name in Preferences.Presets)
        {
            var look = new Preferences(); look.ApplyPreset(name); look.Hour24 = P.Hour24;
            gallery.Children.Add(FaceCard(look, sample, name, name + " preset", P.Preset == name, 104,
                () => { P.ApplyPreset(name); app.Apply(); ShowPage(page); app.Clock.RestorePosition(); }));
        }
        panel.Children.Add(gallery);

        Section("Colours", "Sets the text and accent colours together. Pick your own on the Style page.");
        var palettes = new WrapPanel();
        foreach (var (name, text, accent) in Preferences.Palettes) palettes.Children.Add(PaletteButton(name, text, accent));
        panel.Children.Add(palettes);

        Section("This window");
        var modes = new Dictionary<string, string> { ["Dark"] = "Dark", ["Light"] = "Light", ["Match system"] = "System" };
        Choice("_Appearance", modes.Keys, modes.First(m => m.Value == P.UiTheme).Key, v =>
        {
            P.UiTheme = modes[v];
            // Rebuild after this change finishes so every colour picks up the new palette.
            Dispatcher.UIThread.Post(() => app.ApplyUiTheme(force: true, page: page));
        });

        ShareSection();
    }

    private Button PaletteButton(string name, string text, string accent)
    {
        bool active = P.UseAccent && P.TextColor.Equals(text, StringComparison.OrdinalIgnoreCase) && P.AccentColor.Equals(accent, StringComparison.OrdinalIgnoreCase);
        var content = new StackPanel { Orientation = Orientation.Horizontal };
        foreach (var hex in new[] { text, accent })
            content.Children.Add(new Border { Width = 14, Height = 14, CornerRadius = new CornerRadius(7), Margin = new Thickness(0, 0, 4, 0), Background = Ui.Solid(hex), BorderBrush = Ui.Border, BorderThickness = new Thickness(1), VerticalAlignment = VerticalAlignment.Center });
        content.Children.Add(new TextBlock { Text = name, FontSize = 13, Margin = new Thickness(4, 0, 0, 0), VerticalAlignment = VerticalAlignment.Center });
        var button = new Button { Content = content, Margin = new Thickness(0, 0, 8, 8), Padding = new Thickness(10, 6, 12, 6), BorderBrush = active ? Ui.Accent : Ui.Border };
        AutomationProperties.SetName(button, name + " colours" + (active ? ", selected" : ""));
        button.Click += (_, _) => { P.TextColor = text; P.AccentColor = accent; P.UseAccent = true; app.Apply(); ShowPage(page); };
        return button;
    }

    private void ShareSection()
    {
        Section("Share", "Copy your look as text to back it up or send to someone. Themes work on Windows, Linux and macOS. Position and desktop behaviour stay on this computer.");
        var feedback = Copy("");
        void Say(string text, bool problem) { feedback.Text = text; feedback.Foreground = problem ? Ui.Warning : Ui.Ink; }
        const string unavailable = "The clipboard is not available. Try again.";

        var copy = new Button { Content = "Copy theme", Margin = new Thickness(0, 0, 8, 4) };
        copy.Click += async (_, _) =>
        {
            if (Clipboard == null) { Say(unavailable, true); return; }
            // Clipboard backends differ by desktop and throw their own exception types.
            try { await Clipboard.SetTextAsync(P.ExportTheme()); Say("Theme copied to the clipboard.", false); }
            catch (Exception) { Say(unavailable, true); }
        };
        var paste = new Button { Content = "Paste theme", Margin = new Thickness(0, 0, 8, 4) };
        paste.Click += async (_, _) =>
        {
            string? text;
            try { text = Clipboard == null ? null : await Clipboard.TryGetTextAsync(); }
            catch (Exception) { Say(unavailable, true); return; }
            string? error = P.ImportTheme(text);
            if (error != null) { Say(error, true); return; }
            app.Apply(); app.Clock.RestorePosition(); ShowPage(page);
        };
        var reset = new Button { Content = "Reset to defaults", Margin = new Thickness(0, 0, 8, 4) };
        reset.Click += (_, _) => { app.Reset(); ShowPage(page); };

        var actions = new WrapPanel { Margin = new Thickness(0, 0, 0, 4) };
        actions.Children.Add(copy); actions.Children.Add(paste); actions.Children.Add(reset);
        panel.Children.Add(actions); panel.Children.Add(feedback);
    }

    private void StylePage()
    {
        Section("Layout");
        layoutChoice = Choice("La_yout", Preferences.Layouts, P.Layout, v => { P.Layout = v; RebuildPage(() => layoutChoice?.Focus()); });
        Note(Preferences.DescribeLayout(P.Layout));
        if (P.Layout is "Script" or "Overlay")
        {
            string script = LinuxDesktop.DisplayName(P.ScriptFont);
            Choice("_Handwriting font", LinuxDesktop.FontChoices(script, LinuxDesktop.Script), script, v => P.ScriptFont = v);
            Range("_Number width", .35, 1, P.Condense, .05, v => P.Condense = v, "0%");
        }
        if (P.Layout == "Classic") Choice("Ali_gnment", ["Left", "Center", "Right"], P.Alignment, v => P.Alignment = v);

        Section("Size");
        scale = Range("Overall sca_le", .5, 2, P.Scale, .05, v => P.Scale = v, "0.00'×'");
        Range("Text _size", 32, 160, P.FontSize, 1, v => P.FontSize = v);
        Range("_Opacity", .2, 1, P.Opacity, .05, v => P.Opacity = v, "0%");
        Note("You can also drag the clock’s lower-right corner while it is unlocked.");

        TypeAndColourSections();
        TimeAndDateSections();
    }

    private void TypeAndColourSections()
    {
        Section("Type");
        string font = LinuxDesktop.DisplayName(P.Font);
        Choice("_Font", LinuxDesktop.FontChoices(font), font, v => P.Font = v);
        Note("Presets made for Windows fonts use the built-in equivalents.");
        if (P.Layout == "Spaced")
        {
            const string sameFont = "Same as main font";
            string detailFont = P.DetailFont.Length > 0 ? LinuxDesktop.DisplayName(P.DetailFont) : sameFont;
            var details = LinuxDesktop.FontChoices(LinuxDesktop.Round); details.Insert(0, sameFont);
            if (!details.Contains(detailFont)) details.Insert(1, detailFont);
            Choice("Small te_xt font", details, detailFont, v => P.DetailFont = v == sameFont ? "" : v);
        }
        Choice("_Weight", Preferences.Weights, P.FontWeight, v => P.FontWeight = v);
        Range("Letter s_pacing", -4, 24, P.LetterSpacing, .5, v => P.LetterSpacing = v, "0.0");

        Section("Colour");
        ColorChoice("_Text colour", P.TextColor, v => P.TextColor = v);
        ColorChoice("_Accent colour", P.AccentColor, v => P.AccentColor = v);
        Check("Use the accent for secondary text and indicators", P.UseAccent, v => P.UseAccent = v);
    }

    private void TimeAndDateSections()
    {
        Section("Time", P.Advanced ? "Custom text is on, so it controls the wording. Turn it off in Advanced to use these options." : null);
        Choice("Time for_mat", ["24-hour", "12-hour"], P.Hour24 ? "24-hour" : "12-hour", v => P.Hour24 = v == "24-hour");
        Check("Show seconds", P.Seconds, v => P.Seconds = v);
        Check("Show AM/PM in 12-hour time", P.AmPm, v => P.AmPm = v);

        Section("Date");
        Check("Show weekday", P.Weekday, v => P.Weekday = v);
        Check("Show date", P.Date, v => P.Date = v);
        if (P.Layout == "Classic")
        {
            Choice("Weekday style", Preferences.WeekdayStyles, P.WeekdayStyle, v => P.WeekdayStyle = v);
            Choice("Date format", Preferences.DateStyles, P.DateStyle, v => P.DateStyle = v);
            Note("Long: 12 November 2026. Short: 12 Nov. ISO: 2026-11-12. Numeric: your regional short date. The Line weekday style gives the weekday a large line of its own.");
        }
        Check("Uppercase", P.Uppercase, v => P.Uppercase = v);
    }

    private void EffectsPage()
    {
        Section("Seconds");
        Choice("Seconds _indicator", Preferences.Indicators, P.SecondsIndicator, v => P.SecondsIndicator = v);
        Note("Bar fills across each minute. Segments fill every two seconds. Dots mark every second.");
        Check("Blink the time separator", P.BlinkSeparator, v => P.BlinkSeparator = v);

        Section("Background");
        Choice("Bac_kground", ["Transparent", "Card", "Solid"], P.Background, v => { P.Background = v; RebuildPage(); });
        if (P.Background != "Transparent")
        {
            Note("Card has a thin outline. Solid has none.");
            ColorChoice("Background _colour", P.SurfaceColor, v => P.SurfaceColor = v);
            Range("Background o_pacity", .1, 1, P.BackgroundOpacity, .01, v => P.BackgroundOpacity = v, "0%");
            Range("Corner _radius", 0, 48, P.CornerRadius, 1, v => P.CornerRadius = v);
            Check("Scanlines", P.Scanlines, v => P.Scanlines = v);
        }

        Section("Frame and header");
        Choice("_Frame", Preferences.Frames, P.Frame, v => P.Frame = v);
        var caption = new TextBox { Text = P.Caption, MaxLength = 40 };
        Row("_Header text", caption, caption);
        caption.TextChanged += (_, _) => { if (syncing) return; P.Caption = caption.Text ?? ""; app.Apply(); };
        Check("Show time zone", P.ShowZone, v => P.ShowZone = v);

        Section("Glow");
        Check("Glow around the text", P.Glow, v => P.Glow = v, rebuild: true);
        if (P.Glow) Range("Glow _strength", .1, 1, P.GlowStrength, .05, v => P.GlowStrength = v, "0%");
    }

    private void CalendarPage()
    {
        Section("Calendar");
        Check("Show calendar", P.ShowCalendar, v => P.ShowCalendar = v, rebuild: true);
        var gallery = Gallery(3);
        foreach (var style in Preferences.CalendarStyles)
        {
            var look = new Preferences(); look.ImportTheme(P.ExportTheme());
            look.ShowCalendar = true; look.CalendarStyle = style; look.CalendarPlacement = "Below";
            gallery.Children.Add(FaceCard(look, DateTime.Now, style, style + " calendar", P.ShowCalendar && P.CalendarStyle == style, 150,
                () => { P.CalendarStyle = style; P.ShowCalendar = true; app.Apply(); ShowPage(page); app.Clock.RestorePosition(); }));
        }
        panel.Children.Add(gallery);
        Note("Strip shows every day of the month in one row.");

        Section("Options");
        Choice("_Placement", Preferences.CalendarPlacements, P.CalendarPlacement, v => P.CalendarPlacement = v);
        Choice("Week _starts on", Preferences.WeekStarts, P.WeekStart, v => P.WeekStart = v);
        Check("Show week numbers", P.WeekNumbers, v => P.WeekNumbers = v);
        Check("Dim weekends", P.DimWeekends, v => P.DimWeekends = v);
        Check("Show days from other months", P.OtherMonthDays, v => P.OtherMonthDays = v);
        Note("The calendar uses the clock’s font and colours, and stays when you switch presets. Regional follows your system region.");
    }

    private void AdvancedPage()
    {
        Section("Position");
        locked = Check("Lock position", P.Locked, v => { P.Locked = v; if (!v) P.ClickThrough = false; SyncBehavior(); });
        clickThrough = Check("Click through to the windows behind", P.ClickThrough, v => P.ClickThrough = v);
        clickThrough.IsEnabled = P.Locked;
        Note("Needs a locked position. To get control back, use Show clock here, “Unlock and restore interaction” in the tray menu, or open Still again.");
        topmost = Check("Always on top", P.Topmost, v => P.Topmost = v);
        Note("When this is off, Show Desktop may hide the clock. Show clock brings it back.");

        Section("Startup");
        var login = Check("Open Still when I log in", P.LaunchAtLogin, v => app.SetLogin(v));
        login.IsCheckedChanged += (_, _) => { if (syncing) return; syncing = true; login.IsChecked = P.LaunchAtLogin; syncing = false; UpdateStatus(); };
        Note(OperatingSystem.IsMacOS()
            ? "Adds an entry to ~/Library/LaunchAgents that points at this copy of Still."
            : "Adds an entry to ~/.config/autostart that points at this copy of Still.");

        Section("Displays", "Still remembers which display it was on, and moves to the primary one if that display is unplugged.");
        var displays = new WrapPanel();
        foreach (var d in LinuxDesktop.Displays(app.Clock))
        {
            var button = new Button { Content = $"Move to {(d.Primary ? "primary display" : d.Name)} ({d.DpiScale:0%})", Margin = new Thickness(0, 0, 8, 8) };
            button.Click += (_, _) => { P.Position = new SavedPosition(d.Name, 64, 64); app.Clock.RestorePosition(); app.Apply(); };
            displays.Children.Add(button);
        }
        panel.Children.Add(displays);
        CustomTextSection();
    }

    private void CustomTextSection()
    {
        const string ready = "Changes show and save as you type.";
        Section("Custom text", "Write your own clock text, up to three lines and 240 characters. The first line is large.");
        Check("Use custom text", P.Advanced, v => P.Advanced = v);
        var editor = new TextBox { Text = P.Template, AcceptsReturn = true, Height = 92, TextWrapping = TextWrapping.Wrap, FontFamily = Mono, MaxLength = 240, Margin = new Thickness(0, 6, 0, 0) };
        AutomationProperties.SetName(editor, "Custom text");
        panel.Children.Add(editor);
        var validation = Copy(ready); validation.Margin = new Thickness(0, 8, 0, 12); panel.Children.Add(validation);
        void Say(string? error) { validation.Text = error ?? ready; validation.Foreground = error == null ? Ui.Muted : Ui.Warning; }
        editor.TextChanged += (_, _) =>
        {
            string text = (editor.Text ?? "").Replace("\r\n", "\n");
            string? error = TemplateFormatter.Validate(text);
            Say(error);
            if (error != null) return; // Last valid template remains active and saved.
            P.Template = text; app.Apply();
        };
        var tokens = new WrapPanel();
        foreach (string token in TemplateFormatter.Tokens)
        {
            string insert = "{" + token + "}";
            var button = new Button { Content = insert, FontFamily = Mono, FontSize = 12, Padding = new Thickness(9, 5), Margin = new Thickness(0, 0, 6, 6) };
            ToolTip.SetTip(button, "Insert at the cursor");
            button.Click += (_, _) =>
            {
                string current = editor.Text ?? "";
                int start = Math.Min(editor.SelectionStart, editor.SelectionEnd), end = Math.Max(editor.SelectionStart, editor.SelectionEnd);
                start = Math.Clamp(start, 0, current.Length); end = Math.Clamp(end, start, current.Length);
                if (current.Length - (end - start) + insert.Length > editor.MaxLength) { Say("Custom text is limited to 240 characters."); return; }
                editor.Text = current[..start] + insert + current[end..];
                editor.CaretIndex = start + insert.Length; editor.Focus();
            };
            tokens.Children.Add(button);
        }
        panel.Children.Add(tokens);
        Note("{time} follows your 12/24-hour and seconds settings. {date} is the day, month and year. {ampm} is empty in 24-hour time. Placeholders are case-sensitive, and anything else is shown as typed.");
    }
}
