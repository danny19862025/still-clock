using System.Runtime.InteropServices;
using System.Windows.Automation;

namespace Still.App;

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
        var modes = new Dictionary<string, string> { ["Dark"] = "Dark", ["Light"] = "Light", ["Match Windows"] = "System" };
        Choice("_Appearance", modes.Keys, modes.First(m => m.Value == P.UiTheme).Key, v =>
        {
            P.UiTheme = modes[v];
            // Rebuild after this change finishes so every colour picks up the new palette.
            Dispatcher.BeginInvoke(() => app.ApplyUiTheme(force: true, page: page));
        });

        ShareSection();
    }

    private Button PaletteButton(string name, string text, string accent)
    {
        bool active = P.UseAccent && P.TextColor.Equals(text, StringComparison.OrdinalIgnoreCase) && P.AccentColor.Equals(accent, StringComparison.OrdinalIgnoreCase);
        var content = new StackPanel { Orientation = Orientation.Horizontal };
        foreach (var hex in new[] { text, accent })
            content.Children.Add(new Border { Width = 14, Height = 14, CornerRadius = new CornerRadius(7), Margin = new Thickness(0, 0, 4, 0), Background = Ui.Solid(hex), BorderBrush = Ui.Border, BorderThickness = new Thickness(1) });
        content.Children.Add(new TextBlock { Text = name, FontSize = 13, Margin = new Thickness(4, 0, 0, 0), VerticalAlignment = VerticalAlignment.Center });
        var button = new Button { Content = content, Margin = new Thickness(0, 0, 8, 8), Padding = new Thickness(10, 6, 12, 6), BorderBrush = active ? Ui.Accent : Ui.Border };
        AutomationProperties.SetName(button, name + " colours" + (active ? ", selected" : ""));
        button.Click += (_, _) => { P.TextColor = text; P.AccentColor = accent; P.UseAccent = true; app.Apply(); ShowPage(page); };
        return button;
    }

    private void ShareSection()
    {
        Section("Share", "Copy your look as text to back it up or send to someone. Position and desktop behaviour stay on this PC.");
        var feedback = Copy("");
        void Say(string text, bool problem) { feedback.Text = text; feedback.Foreground = problem ? Ui.Warning : Ui.Ink; }
        var actions = new WrapPanel { Margin = new Thickness(0, 0, 0, 4) };
        void Add(string text, Action action)
        {
            var button = new Button { Content = text, Margin = new Thickness(0, 0, 8, 4) };
            button.Click += (_, _) => action();
            actions.Children.Add(button);
        }
        Add("Copy theme", () =>
        {
            try { Clipboard.SetText(P.ExportTheme()); Say("Theme copied to the clipboard.", false); }
            catch (COMException) { Say("The clipboard is busy. Try again.", true); }
        });
        Add("Paste theme", () =>
        {
            string? text;
            try { text = Clipboard.ContainsText() ? Clipboard.GetText() : null; }
            catch (COMException) { Say("The clipboard is busy. Try again.", true); return; }
            string? error = P.ImportTheme(text);
            if (error != null) { Say(error, true); return; }
            app.Apply(); app.Clock.RestorePosition(); ShowPage(page);
        });
        Add("Reset to defaults", () => { app.Reset(); ShowPage(page); });
        panel.Children.Add(actions); panel.Children.Add(feedback);
    }

    private void StylePage()
    {
        Section("Layout");
        layoutChoice = Choice("La_yout", Preferences.Layouts, P.Layout, v => { P.Layout = v; RebuildPage(() => layoutChoice?.Focus()); });
        Note(Preferences.DescribeLayout(P.Layout));
        if (P.Layout is "Script" or "Overlay")
        {
            Choice("_Handwriting font", ScriptFonts(), P.ScriptFont, v => P.ScriptFont = v);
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
        Choice("_Font", AppFonts.Choices(P.Font), P.Font, v => P.Font = v);
        if (FontCatalog.Fallbacks.TryGetValue(P.Font, out var standIn) && !AppFonts.IsInstalled(P.Font))
            Note($"{P.Font} isn’t installed, so Still uses the bundled {standIn}. Install {P.Font} and Still will use it.");
        if (P.Layout == "Spaced")
        {
            const string sameFont = "Same as main font";
            var details = AppFonts.Choices(P.DetailFont.Length > 0 ? P.DetailFont : "Quicksand"); details.Insert(0, sameFont);
            Choice("Small te_xt font", details, P.DetailFont.Length > 0 ? P.DetailFont : sameFont, v => P.DetailFont = v == sameFont ? "" : v);
        }
        Choice("_Weight", Preferences.Weights, P.FontWeight, v => P.FontWeight = v);
        Range("Letter s_pacing", -4, 24, P.LetterSpacing, .5, v => P.LetterSpacing = v, "0.0");

        Section("Colour");
        ColorPicker("_Text colour", P.TextColor, v => P.TextColor = v);
        ColorPicker("_Accent colour", P.AccentColor, v => P.AccentColor = v);
        Check("_Use the accent for secondary text and indicators", P.UseAccent, v => P.UseAccent = v);
    }

    private void TimeAndDateSections()
    {
        Section("Time", P.Advanced ? "Custom text is on, so it controls the wording. Turn it off in Advanced to use these options." : null);
        Choice("Time for_mat", ["24-hour", "12-hour"], P.Hour24 ? "24-hour" : "12-hour", v => P.Hour24 = v == "24-hour");
        Check("Show s_econds", P.Seconds, v => P.Seconds = v);
        Check("Show AM/PM in 12-hour time", P.AmPm, v => P.AmPm = v);

        Section("Date");
        Check("Show weekday", P.Weekday, v => P.Weekday = v);
        Check("Show _date", P.Date, v => P.Date = v);
        if (P.Layout == "Classic")
        {
            Choice("Weekday style", Preferences.WeekdayStyles, P.WeekdayStyle, v => P.WeekdayStyle = v);
            Choice("Date format", Preferences.DateStyles, P.DateStyle, v => P.DateStyle = v);
            Note("Long: 12 November 2026. Short: 12 Nov. ISO: 2026-11-12. Numeric: your regional short date. The Line weekday style gives the weekday a large line of its own.");
        }
        Check("Uppercase", P.Uppercase, v => P.Uppercase = v);
    }

    private List<string> ScriptFonts()
    {
        var installed = Fonts.SystemFontFamilies.Select(f => f.Source).OrderBy(s => s).ToList();
        string[] scripts = ["Segoe Script", "Ink Free", "Segoe Print", "Gabriola", "Lucida Handwriting", "Brush Script MT", "Mistral"];
        var choices = scripts.Where(installed.Contains).Concat(installed.Where(f => !scripts.Contains(f))).ToList();
        if (!choices.Contains(P.ScriptFont)) choices.Insert(0, P.ScriptFont);
        return choices;
    }

    private void EffectsPage()
    {
        Section("Seconds");
        Choice("Seconds _indicator", Preferences.Indicators, P.SecondsIndicator, v => P.SecondsIndicator = v);
        Note("Bar fills across each minute. Segments fill every two seconds. Dots mark every second.");
        Check("_Blink the time separator", P.BlinkSeparator, v => P.BlinkSeparator = v);

        Section("Background");
        Choice("Bac_kground", ["Transparent", "Card", "Solid"], P.Background, v => { P.Background = v; RebuildPage(); });
        if (P.Background != "Transparent")
        {
            Note("Card has a thin outline. Solid has none.");
            ColorPicker("Background _colour", P.SurfaceColor, v => P.SurfaceColor = v);
            Range("Background o_pacity", .1, 1, P.BackgroundOpacity, .01, v => P.BackgroundOpacity = v, "0%");
            Range("Corner _radius", 0, 48, P.CornerRadius, 1, v => P.CornerRadius = v);
            Check("Scan_lines", P.Scanlines, v => P.Scanlines = v);
        }

        Section("Frame and header");
        Choice("_Frame", Preferences.Frames, P.Frame, v => P.Frame = v);
        var caption = new TextBox { Text = P.Caption, MaxLength = 40 };
        Row("_Header text", caption, caption);
        caption.TextChanged += (_, _) => { if (syncing) return; P.Caption = caption.Text; app.Apply(); };
        Check("Show time _zone", P.ShowZone, v => P.ShowZone = v);

        Section("Glow");
        Check("_Glow around the text", P.Glow, v => P.Glow = v, rebuild: true);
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
        Note("The calendar uses the clock’s font and colours, and stays when you switch presets. Regional follows your Windows region.");
    }

    private void AdvancedPage()
    {
        Section("Position");
        locked = Check("_Lock position", P.Locked, v => { P.Locked = v; if (!v) P.ClickThrough = false; SyncBehavior(); });
        clickThrough = Check("_Click through to the windows behind", P.ClickThrough, v => P.ClickThrough = v);
        clickThrough.IsEnabled = P.Locked;
        Note("Needs a locked position. To get control back, use Show clock here or “Unlock and restore interaction” in the tray menu.");
        topmost = Check("Always on _top", P.Topmost, v => P.Topmost = v);
        Note("When this is off, Windows + D may hide the clock. Show clock brings it back.");

        Section("Startup");
        // Windows decides the final state (the user or a policy can override it), so the switch follows SyncBehavior.
        login = Check("_Open Still when I sign in", P.LaunchAtLogin, v => _ = app.SetLoginAsync(v));
        login.IsEnabled = app.SignInChangeable;
        loginNote = Copy(SignInHelp()); loginNote.Margin = new Thickness(0, 0, 0, 8);
        panel.Children.Add(loginNote);

        Section("Displays", "Still remembers which display it was on, and moves to the primary one if that display is unplugged.");
        var displays = new WrapPanel();
        foreach (var d in NativeDesktop.Displays())
        {
            var button = new Button { Content = $"Move to {(d.Primary ? "primary display" : d.Name.Replace(@"\\.\DISPLAY", "display "))} ({d.DpiScale:0%})", Margin = new Thickness(0, 0, 8, 8) };
            button.Click += (_, _) => { P.Position = new SavedPosition(d.Name, 64, 64); app.Clock.RestorePosition(); app.Apply(); };
            displays.Children.Add(button);
        }
        panel.Children.Add(displays);
        CustomTextSection();
    }

    private string SignInHelp() => app.StartupNotice ?? "You can also change this in Windows under Settings > Apps > Startup.";

    private void CustomTextSection()
    {
        const string ready = "Changes show and save as you type.";
        Section("Custom text", "Write your own clock text, up to three lines and 240 characters. The first line is large.");
        Check("_Use custom text", P.Advanced, v => P.Advanced = v);
        var editor = new TextBox { Text = P.Template, AcceptsReturn = true, Height = 92, TextWrapping = TextWrapping.Wrap, VerticalScrollBarVisibility = ScrollBarVisibility.Auto, FontFamily = Mono, MaxLength = 240, Margin = new Thickness(0, 6, 0, 0) };
        AutomationProperties.SetName(editor, "Custom text");
        panel.Children.Add(editor);
        var validation = Copy(ready); validation.Margin = new Thickness(0, 8, 0, 12); panel.Children.Add(validation);
        void Say(string? error) { validation.Text = error ?? ready; validation.Foreground = error == null ? Ui.Muted : Ui.Warning; }
        editor.TextChanged += (_, _) =>
        {
            string? error = TemplateFormatter.Validate(editor.Text);
            Say(error);
            if (error != null) return; // Last valid template remains active and saved.
            P.Template = editor.Text; app.Apply();
        };
        var tokens = new WrapPanel();
        foreach (string token in TemplateFormatter.Tokens)
        {
            string insert = "{" + token + "}";
            var button = new Button { Content = insert, FontFamily = Mono, FontSize = 12, Padding = new Thickness(9, 5, 9, 5), Margin = new Thickness(0, 0, 6, 6), ToolTip = "Insert at the cursor" };
            button.Click += (_, _) =>
            {
                if (editor.Text.Length - editor.SelectionLength + insert.Length > editor.MaxLength) { Say("Custom text is limited to 240 characters."); return; }
                int start = editor.SelectionStart;
                editor.SelectedText = insert; editor.Select(start + insert.Length, 0); editor.Focus();
            };
            tokens.Children.Add(button);
        }
        panel.Children.Add(tokens);
        Note("{time} follows your 12/24-hour and seconds settings. {date} is the day, month and year. {ampm} is empty in 24-hour time. Placeholders are case-sensitive, and anything else is shown as typed.");
    }
}
