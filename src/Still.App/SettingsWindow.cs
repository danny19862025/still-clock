using System.Windows.Automation;
using System.Windows.Input;
using System.Windows.Media.Effects;
using Forms = System.Windows.Forms;

namespace Still.App;

public sealed class SettingsWindow : Window
{
    private static readonly string[] Pages = ["Theme", "Style", "Effects", "Calendar", "Weather", "Advanced"];
    private readonly ClockApplication app;
    private readonly ClockFace preview = new();
    private readonly StackPanel panel = new();
    private readonly ScrollViewer scroll = new();
    private readonly TextBlock status = new();
    private readonly TextBlock previewCaption = new();
    private readonly TextBlock clockReadout = new();
    private readonly Border previewGlow = new();
    private readonly Dictionary<string, Button> navigation = [];
    private string page = "Theme";
    private CheckBox? locked, clickThrough, topmost, login;
    private TextBlock? loginNote;
    private Slider? scale;
    private bool syncing;
    private Preferences P => app.Preferences;

    // Chrome colours follow the Dark/Light/System choice; the window is rebuilt when it changes.
    private static Brush Muted => Ui.Muted;
    private static Brush Accent => Ui.Accent;
    private static Brush Magenta => Ui.Warning;
    private static Brush Line => Ui.Line;
    private static readonly FontFamily Mono = new("Cascadia Mono, Consolas");

    public SettingsWindow(ClockApplication application)
    {
        app = application;
        Style = (Style)Application.Current.FindResource(typeof(Window));
        Title = "Still — Settings";
        Width = Math.Min(1120, SystemParameters.WorkArea.Width - 32);
        Height = Math.Min(860, SystemParameters.WorkArea.Height - 32);
        MinWidth = Math.Min(760, SystemParameters.WorkArea.Width - 32);
        MinHeight = Math.Min(540, SystemParameters.WorkArea.Height - 32);
        WindowStartupLocation = WindowStartupLocation.CenterScreen;
        Icon = System.Windows.Media.Imaging.BitmapFrame.Create(new Uri("pack://application:,,,/still.ico"));
        WindowStyle = WindowStyle.None;
        ResizeMode = ResizeMode.CanResizeWithGrip;
        WindowFrame.Apply(this, resizable: true);
        FontFamily = new FontFamily("Segoe UI Variable Text, Segoe UI");

        var root = new Grid { Background = Ui.Window };
        root.RowDefinitions.Add(new RowDefinition { Height = new GridLength(56) });
        root.RowDefinitions.Add(new RowDefinition());
        root.RowDefinitions.Add(new RowDefinition { Height = new GridLength(74) });
        Content = root;

        // ---- Title bar ----
        var titlebar = new Border { Background = Ui.Titlebar, BorderBrush = Line, BorderThickness = new Thickness(0, 0, 0, 1) };
        root.Children.Add(titlebar);
        var titleGrid = new Grid(); titlebar.Child = titleGrid;
        var brand = new StackPanel { Orientation = Orientation.Horizontal, Margin = new Thickness(26, 0, 0, 0), VerticalAlignment = VerticalAlignment.Center };
        brand.Children.Add(new Border { Width = 10, Height = 10, Background = Accent, Margin = new Thickness(0, 0, 14, 0), RenderTransform = new RotateTransform(45), RenderTransformOrigin = new Point(.5, .5), Effect = new DropShadowEffect { Color = Ui.AccentColor, ShadowDepth = 0, BlurRadius = 12 } });
        brand.Children.Add(new TextBlock { Text = "STILL", FontSize = 19, FontWeight = FontWeights.SemiBold, VerticalAlignment = VerticalAlignment.Center });
        brand.Children.Add(new TextBlock { Text = "  //  CHRONO INTERFACE", FontFamily = Mono, FontSize = 12, Foreground = Muted, VerticalAlignment = VerticalAlignment.Center });
        titleGrid.Children.Add(brand);
        titlebar.MouseLeftButtonDown += (_, e) => { if (e.ClickCount == 2) WindowState = WindowState == WindowState.Maximized ? WindowState.Normal : WindowState.Maximized; else DragMove(); };
        var chrome = new StackPanel { Orientation = Orientation.Horizontal, HorizontalAlignment = HorizontalAlignment.Right };
        titleGrid.Children.Add(chrome);
        // About and Buy Me a Coffee sit at the top, beside the window controls.
        var about = new Button { Content = "_About", Padding = new Thickness(14, 5, 14, 5), Margin = new Thickness(0, 0, 8, 0), VerticalAlignment = VerticalAlignment.Center, FontSize = 12.5, ToolTip = "About Still and support (F1)" };
        AutomationProperties.SetName(about, "About Still");
        about.Click += (_, _) => app.OpenAbout();
        chrome.Children.Add(about);
        var coffee = new Button { Content = AboutWindow.CoffeeIcon(20), Padding = new Thickness(7, 4, 7, 4), Margin = new Thickness(0, 0, 18, 0), VerticalAlignment = VerticalAlignment.Center, ToolTip = "Support Danny on Buy Me a Coffee" };
        AutomationProperties.SetName(coffee, "Buy Me a Coffee — support Danny");
        coffee.Click += (_, _) => AboutWindow.Open(Links.Coffee);
        chrome.Children.Add(coffee);
        clockReadout.FontFamily = Mono; clockReadout.FontSize = 12; clockReadout.Foreground = Accent; clockReadout.VerticalAlignment = VerticalAlignment.Center; clockReadout.Margin = new Thickness(0, 0, 18, 0);
        chrome.Children.Add(clockReadout);
        foreach (var (text, name, action) in new (string, string, Action)[] { ("−", "Minimize", () => WindowState = WindowState.Minimized), ("□", "Maximize", () => WindowState = WindowState == WindowState.Maximized ? WindowState.Normal : WindowState.Maximized), ("×", "Close", Close) })
        {
            var button = new Button { Content = text, Width = 48, Background = Brushes.Transparent, BorderThickness = new Thickness(0), FontSize = 20, Padding = new Thickness(0) };
            AutomationProperties.SetName(button, name);
            button.Click += (_, _) => action(); chrome.Children.Add(button);
        }

        // ---- Body: preview stage + controls ----
        var body = new Grid { Margin = new Thickness(26, 22, 26, 20) }; Grid.SetRow(body, 1); root.Children.Add(body);
        body.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1.05, GridUnitType.Star) });
        body.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
        var left = new Border { Margin = new Thickness(0, 0, 26, 0), CornerRadius = new CornerRadius(6), BorderBrush = Line, BorderThickness = new Thickness(1), Background = new LinearGradientBrush(Color.FromRgb(6, 12, 24), Color.FromRgb(14, 8, 30), 45), ClipToBounds = true };
        body.Children.Add(left);
        var stage = new Grid { Background = StageBrush() }; left.Child = stage;
        previewGlow.Width = 420; previewGlow.Height = 260; previewGlow.HorizontalAlignment = HorizontalAlignment.Center; previewGlow.VerticalAlignment = VerticalAlignment.Center;
        stage.Children.Add(previewGlow);
        stage.Children.Add(new Viewbox { Child = preview, Stretch = Stretch.Uniform, StretchDirection = StretchDirection.DownOnly, Margin = new Thickness(28), VerticalAlignment = VerticalAlignment.Center });
        stage.Children.Add(new TextBlock { Text = "LIVE PREVIEW", FontFamily = Mono, FontSize = 10, Foreground = Ui.StageAccent, Margin = new Thickness(16, 14, 0, 0), HorizontalAlignment = HorizontalAlignment.Left, VerticalAlignment = VerticalAlignment.Top });
        previewCaption.Foreground = Ui.StageMuted; previewCaption.FontFamily = Mono; previewCaption.FontSize = 10; previewCaption.Margin = new Thickness(16, 0, 16, 14);
        previewCaption.VerticalAlignment = VerticalAlignment.Bottom; previewCaption.HorizontalAlignment = HorizontalAlignment.Left; previewCaption.TextTrimming = TextTrimming.CharacterEllipsis;
        stage.Children.Add(previewCaption);

        var right = new Grid(); Grid.SetColumn(right, 1); body.Children.Add(right);
        right.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto }); right.RowDefinitions.Add(new RowDefinition());
        var nav = new UniformGridCompat(Pages.Length) { Margin = new Thickness(0, 0, 0, 18) }; right.Children.Add(nav);
        for (int i = 0; i < Pages.Length; i++)
        {
            string name = Pages[i];
            var button = new Button { Content = $"0{i + 1} {name.ToUpperInvariant()}", FontFamily = Mono, Margin = new Thickness(0, 0, 3, 0), Padding = new Thickness(2, 11, 2, 11), FontSize = 10.5, BorderThickness = new Thickness(0, 0, 0, 2) };
            AutomationProperties.SetName(button, name);
            button.Click += (_, _) => ShowPage(name); nav.Children.Add(button); navigation[name] = button;
        }
        scroll.Content = panel; scroll.VerticalScrollBarVisibility = ScrollBarVisibility.Auto; scroll.HorizontalScrollBarVisibility = ScrollBarVisibility.Disabled;
        scroll.Padding = new Thickness(0, 0, 8, 0); Grid.SetRow(scroll, 1); right.Children.Add(scroll);

        // ---- Footer ----
        var footer = new Border { BorderBrush = Line, BorderThickness = new Thickness(0, 1, 0, 0), Padding = new Thickness(26, 16, 26, 16) }; Grid.SetRow(footer, 2); root.Children.Add(footer);
        var actions = new Grid(); footer.Child = actions;
        var restore = new Button { Content = "Show clock", Width = 140, HorizontalAlignment = HorizontalAlignment.Left }; restore.Click += (_, _) => app.Unlock(); actions.Children.Add(restore);
        status.FontSize = 11; status.FontFamily = Mono; status.Foreground = Muted; status.VerticalAlignment = VerticalAlignment.Center; status.HorizontalAlignment = HorizontalAlignment.Center; status.MaxWidth = 460; status.TextWrapping = TextWrapping.Wrap; actions.Children.Add(status);
        var done = new Button { Content = "_Done", Width = 128, HorizontalAlignment = HorizontalAlignment.Right, Background = Accent, Foreground = Ui.OnAccent, BorderBrush = Accent, FontWeight = FontWeights.SemiBold }; done.Click += (_, _) => Close(); actions.Children.Add(done);

        SizeChanged += (_, _) =>
        {
            bool compact = ActualWidth < 880;
            left.Visibility = compact ? Visibility.Collapsed : Visibility.Visible;
            body.ColumnDefinitions[0].Width = compact ? new GridLength(0) : new GridLength(1.05, GridUnitType.Star);
            status.MaxWidth = compact ? 220 : 460;
        };
        PreviewKeyDown += (_, e) =>
        {
            if (e.Key == Key.Escape) { Close(); e.Handled = true; }
            if (e.Key == Key.F1) { app.OpenAbout(); e.Handled = true; }
            if (Keyboard.Modifiers == ModifierKeys.Control && e.Key >= Key.D1 && e.Key < Key.D1 + Pages.Length)
            { ShowPage(Pages[e.Key - Key.D1]); e.Handled = true; }
        };
        app.Updated += OnUpdated;
        Closed += (_, _) => app.Updated -= OnUpdated;
        ShowPage(page); RefreshPreview(DateTime.Now);
    }

    // A faint blueprint grid behind the preview.
    private static Brush StageBrush()
    {
        var lines = new GeometryGroup();
        lines.Children.Add(new LineGeometry(new Point(0, 0), new Point(32, 0)));
        lines.Children.Add(new LineGeometry(new Point(0, 0), new Point(0, 32)));
        var tile = new DrawingBrush(new GeometryDrawing(null, new Pen(new SolidColorBrush(Color.FromArgb(26, 0, 229, 255)), 1), lines))
        { TileMode = TileMode.Tile, Viewport = new Rect(0, 0, 32, 32), ViewportUnits = BrushMappingMode.Absolute, Viewbox = new Rect(0, 0, 32, 32), ViewboxUnits = BrushMappingMode.Absolute };
        return tile;
    }

    private void OnUpdated() { RefreshPreview(DateTime.Now); UpdateStatus(); }
    public void RefreshPreview(DateTime time)
    {
        preview.Update(P, time);
        clockReadout.Text = time.ToString("HH:mm:ss") + "  ·  " + TemplateFormatter.ZoneTag(time);
        var accent = (Color)ColorConverter.ConvertFromString(P.UseAccent ? P.AccentColor : P.TextColor);
        previewGlow.Background = new RadialGradientBrush(Color.FromArgb(48, accent.R, accent.G, accent.B), Colors.Transparent);
        string surface = P.Background == "Card" ? "TRANSLUCENT CARD" : P.Background == "Solid" ? "SOLID PANEL" : "TRANSPARENT";
        previewCaption.Text = $"{P.Preset.ToUpperInvariant()}  /  {P.Scale:0.00}×  /  {surface}  /  FX {(P.Glow ? "GLOW " : "")}{(P.Gradient ? "GRADIENT " : "")}{(P.Scanlines ? "SCANLINES " : "")}{(P.Frame != "None" ? P.Frame.ToUpperInvariant() : "")}".TrimEnd();
        if (scale != null && Math.Abs(scale.Value - P.Scale) > .001) { syncing = true; scale.Value = P.Scale; syncing = false; }
    }
    public void UpdateStatus() => status.Text = app.StartupNotice ?? app.Store.Notice ?? "●  SAVED AUTOMATICALLY";
    private string SignInHelp() => app.StartupNotice
        ?? "Optional and off initially. Windows lists Still under Settings > Apps > Startup, where you can also turn it off.";

    public void SyncBehavior()
    {
        syncing = true;
        if (locked != null) locked.IsChecked = P.Locked;
        if (clickThrough != null) { clickThrough.IsEnabled = P.Locked; clickThrough.IsChecked = P.ClickThrough; }
        if (topmost != null) topmost.IsChecked = P.Topmost;
        if (login != null) { login.IsChecked = P.LaunchAtLogin; login.IsEnabled = app.SignInChangeable; }
        if (loginNote != null) loginNote.Text = SignInHelp();
        syncing = false;
    }

    private void ShowPage(string name)
    {
        double offset = name == page ? scroll.VerticalOffset : 0;
        page = name; panel.Children.Clear(); locked = clickThrough = topmost = login = null; loginNote = null; scale = null;
        foreach (var (key, button) in navigation)
        {
            button.Background = key == name ? Ui.SelectedTint : Brushes.Transparent;
            button.Foreground = key == name ? Accent : Muted;
            button.BorderBrush = key == name ? Accent : Line;
        }
        switch (name)
        {
            case "Theme": Theme(); break;
            case "Style": StylePage(); break;
            case "Effects": Effects(); break;
            case "Calendar": CalendarPage(); break;
            case "Weather": WeatherPage(); break;
            default: Advanced(); break;
        }
        UpdateStatus();
        // Rebuilding the page after a click keeps the reader's place.
        scroll.UpdateLayout(); scroll.ScrollToVerticalOffset(offset);
    }

    // ---- Control helpers ----
    private static TextBlock Copy(string text, double size = 12) => new() { Text = text, FontSize = size, Foreground = Muted, TextWrapping = TextWrapping.Wrap, LineHeight = size * 1.5 };
    private static Brush Rule() { var a = Ui.AccentColor; return new LinearGradientBrush(Color.FromArgb(90, a.R, a.G, a.B), Colors.Transparent, 0); }
    private void Section(string title, string? subtitle = null)
    {
        var header = new Grid { Margin = new Thickness(0, panel.Children.Count == 0 ? 0 : 26, 0, 10) };
        header.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto }); header.ColumnDefinitions.Add(new ColumnDefinition());
        header.Children.Add(new TextBlock { Text = "// " + title.ToUpperInvariant(), FontFamily = Mono, FontSize = 11.5, FontWeight = FontWeights.SemiBold, Foreground = Accent, Margin = new Thickness(0, 0, 12, 0) });
        var rule = new Border { Height = 1, VerticalAlignment = VerticalAlignment.Center, Background = Rule() };
        Grid.SetColumn(rule, 1); header.Children.Add(rule);
        panel.Children.Add(header);
        if (subtitle != null) { var t = Copy(subtitle); t.Margin = new Thickness(0, 0, 0, 10); panel.Children.Add(t); }
    }
    private void Field(string name, Control control)
    {
        panel.Children.Add(new Label { Content = name, Target = control, Margin = new Thickness(0, 9, 0, 0) });
        AutomationProperties.SetName(control, name.Replace("_", "")); panel.Children.Add(control);
    }
    private ComboBox Choice(string name, IEnumerable<string> values, string selected, Action<string> change)
    {
        var combo = new ComboBox { ItemsSource = values.ToArray(), SelectedItem = selected };
        combo.SelectionChanged += (_, _) => { if (syncing || combo.SelectedItem is not string value) return; change(value); app.Apply(); };
        Field(name, combo); return combo;
    }
    private CheckBox Check(string name, bool value, Action<bool> change, bool rebuild = false)
    {
        var box = new CheckBox { Content = name, IsChecked = value };
        box.Click += (_, _) => { if (syncing) return; change(box.IsChecked == true); app.Apply(); if (rebuild) ShowPage(page); };
        panel.Children.Add(box); return box;
    }
    private Slider Range(string name, double min, double max, double value, double step, Action<double> change, string format = "0")
    {
        var slider = new Slider { Minimum = min, Maximum = max, Value = value, TickFrequency = step, SmallChange = step, LargeChange = step * 5 };
        var label = new Label { Content = $"{name}  ·  {value.ToString(format)}", Target = slider, Margin = new Thickness(0, 9, 0, 0) };
        AutomationProperties.SetName(slider, name.Replace("_", "")); panel.Children.Add(label); panel.Children.Add(slider);
        slider.ValueChanged += (_, _) => { label.Content = $"{name}  ·  {slider.Value.ToString(format)}"; if (syncing) return; change(slider.Value); app.Apply(); };
        return slider;
    }
    private void ColorPicker(string name, string selected, Action<string> change)
    {
        var chip = new Border { Width = 18, Height = 18, CornerRadius = new CornerRadius(3), Margin = new Thickness(0, 0, 12, 0), BorderBrush = Line, BorderThickness = new Thickness(1), Background = new SolidColorBrush((Color)ColorConverter.ConvertFromString(selected)) };
        var label = new TextBlock { Text = "Pick…", VerticalAlignment = VerticalAlignment.Center };
        var content = new StackPanel { Orientation = Orientation.Horizontal }; content.Children.Add(chip); content.Children.Add(label);
        var button = new Button { Content = content, HorizontalContentAlignment = HorizontalAlignment.Left };
        AutomationProperties.SetName(button, name.Replace("_", ""));
        // Type or paste a hex code (#FF2BD6, FF2BD6 or #F2D); a valid code applies as you type.
        var hex = new TextBox { Text = selected.ToUpperInvariant(), FontFamily = Mono, Width = 120, MaxLength = 9, Margin = new Thickness(10, 0, 0, 0), VerticalContentAlignment = VerticalAlignment.Center, ToolTip = "Type a hex colour such as #FF2BD6 or #F2D" };
        AutomationProperties.SetName(hex, name.Replace("_", "") + " hex code");
        var row = new DockPanel();
        DockPanel.SetDock(hex, Dock.Right); row.Children.Add(hex); row.Children.Add(button);
        panel.Children.Add(new Label { Content = name, Target = hex, Margin = new Thickness(0, 9, 0, 0) });
        panel.Children.Add(row);
        bool updating = false;
        void Set(string value, bool fromText)
        {
            if (value.Equals(selected, StringComparison.OrdinalIgnoreCase)) return;
            selected = value;
            chip.Background = new SolidColorBrush((Color)ColorConverter.ConvertFromString(selected));
            if (!fromText) { updating = true; hex.Text = selected; updating = false; }
            change(selected); app.Apply();
        }
        button.Click += (_, _) =>
        {
            using var dialog = new Forms.ColorDialog { FullOpen = true, Color = System.Drawing.ColorTranslator.FromHtml(selected), CustomColors = [0xFFE500, 0xD62BFF, 0x66FF00, 0x00B0FF, 0xFF6B9D, 0x3D4DFF, 0xEDF3F5, 0x1A0A04] };
            if (dialog.ShowDialog() != Forms.DialogResult.OK) return;
            Set($"#{dialog.Color.R:X2}{dialog.Color.G:X2}{dialog.Color.B:X2}", false);
        };
        hex.TextChanged += (_, _) =>
        {
            if (updating) return;
            string? value = Preferences.ParseHexColor(hex.Text);
            if (value == null && !string.IsNullOrWhiteSpace(hex.Text)) hex.BorderBrush = Magenta; else hex.ClearValue(Control.BorderBrushProperty);
            if (value != null) Set(value, true);
        };
        // Leaving the box (or pressing Enter) tidies it to the colour in use, e.g. "f2d" → "#FF22DD".
        void Tidy() { updating = true; hex.Text = selected; hex.ClearValue(Control.BorderBrushProperty); updating = false; }
        hex.LostKeyboardFocus += (_, _) => Tidy();
        hex.KeyDown += (_, e) => { if (e.Key == Key.Enter) { Tidy(); e.Handled = true; } };
    }
    private void Note(string text) { var t = Copy(text, 11.5); t.Margin = new Thickness(0, 2, 0, 4); panel.Children.Add(t); }

    // ---- Pages ----
    private void Theme()
    {
        Section("Settings appearance", "Colours for this window and About. The clock itself keeps its own look.");
        var modes = new UniformGridCompat(3) { Margin = new Thickness(0, 0, 0, 4) };
        foreach (var (mode, label) in new[] { ("Dark", "Dark"), ("Light", "Light"), ("System", "Match Windows") })
        {
            bool active = P.UiTheme == mode;
            var button = new Button { Content = label, Margin = new Thickness(0, 0, 8, 0), BorderBrush = active ? Accent : Line, BorderThickness = new Thickness(active ? 1.5 : 1), Background = active ? Ui.SelectedTint : Ui.Control, Foreground = active ? Accent : Ui.Ink };
            AutomationProperties.SetName(button, label + " settings appearance");
            button.Click += (_, _) =>
            {
                if (P.UiTheme == mode) return;
                P.UiTheme = mode; app.Apply();
                // Rebuild after this click finishes so every colour picks up the new palette.
                Dispatcher.BeginInvoke(() => app.ApplyUiTheme(force: true, page: page));
            };
            modes.Children.Add(button);
        }
        panel.Children.Add(modes);

        Section("Presets", "Each preset is a starting point. Change anything afterwards on the Style and Effects pages.");
        var gallery = new UniformGridCompat(2);
        var sample = DateTime.Now;
        foreach (var name in Preferences.Presets)
        {
            var look = new Preferences(); look.ApplyPreset(name); look.Hour24 = P.Hour24;
            var face = new ClockFace(); face.Update(look, sample);
            bool active = P.Preset == name;
            var card = new Grid();
            card.RowDefinitions.Add(new RowDefinition { Height = new GridLength(86) }); card.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
            card.Children.Add(new Viewbox { Child = face, Stretch = Stretch.Uniform, Margin = new Thickness(6, 8, 6, 4) });
            var title = new TextBlock { Text = (name == "Typography" ? "TYPE" : name.ToUpperInvariant()), FontFamily = Mono, FontSize = 11, Foreground = active ? Ui.StageAccent : Ui.StageMuted, HorizontalAlignment = HorizontalAlignment.Center, Margin = new Thickness(0, 4, 0, 2) };
            Grid.SetRow(title, 1); card.Children.Add(title);
            var button = new Button { Content = card, Margin = new Thickness(0, 0, 8, 8), Padding = new Thickness(6), HorizontalContentAlignment = HorizontalAlignment.Stretch,
                BorderBrush = active ? Accent : Line, BorderThickness = new Thickness(active ? 1.5 : 1), Background = active ? new SolidColorBrush(Color.FromRgb(8, 30, 44)) : new LinearGradientBrush(Color.FromRgb(8, 16, 30), Color.FromRgb(14, 10, 30), 45) };
            AutomationProperties.SetName(button, (name == "Typography" ? "Type" : name) + " preset");
            button.Click += (_, _) => { P.ApplyPreset(name); app.Apply(); ShowPage(page); app.Clock.RestorePosition(); };
            gallery.Children.Add(button);
        }
        panel.Children.Add(gallery);

        Section("Colour palettes", "Sets the text and accent colours together. Fine-tune both on the Style page.");
        var palettes = new WrapPanel();
        foreach (var (name, text, accent) in Preferences.Palettes)
        {
            bool active = P.TextColor.Equals(text, StringComparison.OrdinalIgnoreCase) && P.AccentColor.Equals(accent, StringComparison.OrdinalIgnoreCase);
            var chips = new StackPanel { Orientation = Orientation.Horizontal };
            foreach (var hex in new[] { text, accent })
                chips.Children.Add(new Border { Width = 14, Height = 14, CornerRadius = new CornerRadius(7), Margin = new Thickness(0, 0, 4, 0), Background = new SolidColorBrush((Color)ColorConverter.ConvertFromString(hex)) });
            chips.Children.Add(new TextBlock { Text = " " + name.ToUpperInvariant(), FontFamily = Mono, FontSize = 11, VerticalAlignment = VerticalAlignment.Center, Foreground = active ? Accent : Ui.Ink });
            var button = new Button { Content = chips, Margin = new Thickness(0, 0, 8, 8), Padding = new Thickness(10, 7, 12, 7), BorderBrush = active ? Accent : Line };
            AutomationProperties.SetName(button, name + " palette");
            button.Click += (_, _) => { P.TextColor = text; P.AccentColor = accent; P.UseAccent = true; app.Apply(); ShowPage(page); };
            palettes.Children.Add(button);
        }
        panel.Children.Add(palettes);

        Section("Share a theme", "Copy your look as text to keep a backup or send to a friend. Position and desktop behaviour stay on this PC.");
        var share = new UniformGridCompat(2);
        var feedback = Copy(""); feedback.Margin = new Thickness(0, 4, 0, 0);
        var copy = new Button { Content = "Copy theme", Margin = new Thickness(0, 0, 8, 0) };
        copy.Click += (_, _) =>
        {
            try { Clipboard.SetText(P.ExportTheme()); feedback.Text = "Theme copied to the clipboard."; feedback.Foreground = Accent; }
            catch (System.Runtime.InteropServices.COMException) { feedback.Text = "The clipboard is busy. Try again."; feedback.Foreground = Magenta; }
        };
        var paste = new Button { Content = "Paste theme", Margin = new Thickness(0, 0, 8, 0) };
        paste.Click += (_, _) =>
        {
            string? text = null;
            try { if (Clipboard.ContainsText()) text = Clipboard.GetText(); } catch (System.Runtime.InteropServices.COMException) { }
            string? error = P.ImportTheme(text);
            if (error != null) { feedback.Text = error; feedback.Foreground = Magenta; return; }
            app.Apply(); app.Clock.RestorePosition(); ShowPage(page);
        };
        share.Children.Add(copy); share.Children.Add(paste);
        panel.Children.Add(share); panel.Children.Add(feedback);
        var reset = new Button { Content = "Reset to defaults", HorizontalAlignment = HorizontalAlignment.Left, Margin = new Thickness(0, 18, 0, 0) };
        reset.Click += (_, _) => { app.Reset(); ShowPage(page); }; panel.Children.Add(reset);
    }

    private void StylePage()
    {
        Section("Layout");
        Choice("La_yout", Preferences.Layouts, P.Layout, v => P.Layout = v);
        Note("Flip: split-flap tiles in a recessed tray with the weekday and date across the top; its tray and tiles take their colours from the surface tint. Spaced: a wide, letter-spaced weekday with the full date and a dashed time line beneath. Poster: a huge day number with the month across it and the weekday up the side. Script: a tall day number, the month up the side, a handwritten weekday and a bold time. Overlay: a big see-through time with a handwritten weekday across it and the date below. Arc: hours over minutes with a glowing arc and a small date; a seconds indicator turns the arc into a seconds sweep. Split: a bold accent hour, minutes with small raised seconds, and a compact date, on a flat panel. Alignment, date format and weekday style apply to Classic.");
        Check("Fade the big day number", P.Fade, v => P.Fade = v);
        var allFonts = Fonts.SystemFontFamilies.Select(f => f.Source).OrderBy(s => s).ToList();
        string[] scripts = ["Segoe Script", "Ink Free", "Segoe Print", "Gabriola", "Lucida Handwriting", "Brush Script MT", "Mistral"];
        var scriptChoices = scripts.Where(allFonts.Contains).Concat(allFonts.Where(f => !scripts.Contains(f))).ToList();
        if (!scriptChoices.Contains(P.ScriptFont)) scriptChoices.Insert(0, P.ScriptFont);
        Choice("Script _handwriting font", scriptChoices, P.ScriptFont, v => P.ScriptFont = v);
        Range("Script / Overlay number _width", .35, 1, P.Condense, .05, v => P.Condense = v, "0%");

        Section("Typeface");
        var fonts = AppFonts.Choices(P.Font);
        Choice("_Font", fonts, P.Font, v => P.Font = v);
        if (FontCatalog.Fallbacks.TryGetValue(P.Font, out var standIn) && !AppFonts.IsInstalled(P.Font))
            Note($"{P.Font} isn't installed, so Still uses the bundled {standIn} instead. Install {P.Font} yourself and Still will use it automatically.");
        const string sameFont = "Same as main font";
        var details = AppFonts.Choices(P.DetailFont.Length > 0 ? P.DetailFont : "Quicksand"); details.Insert(0, sameFont);
        Choice("Small te_xt font", details, P.DetailFont.Length > 0 ? P.DetailFont : sameFont, v => P.DetailFont = v == sameFont ? "" : v);
        Note("Used for the date and time lines of the Spaced layout. Quicksand and Michroma are bundled with Still.");
        Choice("_Weight", Preferences.Weights, P.FontWeight, v => P.FontWeight = v);
        Range("_Size", 32, 160, P.FontSize, 1, v => P.FontSize = v);
        Range("Letter _spacing", -4, 24, P.LetterSpacing, .5, v => P.LetterSpacing = v, "0.0");

        Section("Colour");
        ColorPicker("_Text colour", P.TextColor, v => P.TextColor = v);
        ColorPicker("_Accent colour", P.AccentColor, v => P.AccentColor = v);
        Check("Use accent for secondary text, glow and indicators", P.UseAccent, v => P.UseAccent = v);

        Section("Time", P.Advanced ? "A custom template controls the text. Turn it off in Advanced to use the time and date options." : null);
        Choice("Time _format", ["24-hour", "12-hour"], P.Hour24 ? "24-hour" : "12-hour", v => P.Hour24 = v == "24-hour");
        Check("Show s_econds", P.Seconds, v => P.Seconds = v);
        Check("Show A_M/PM in 12-hour time", P.AmPm, v => P.AmPm = v);

        Section("Date");
        Check("Show _weekday", P.Weekday, v => P.Weekday = v);
        Choice("Weekday st_yle", Preferences.WeekdayStyles, P.WeekdayStyle, v => P.WeekdayStyle = v);
        Note("Line shows the weekday as a large line of its own.");
        Check("Show _date", P.Date, v => P.Date = v);
        Choice("Date f_ormat", Preferences.DateStyles, P.DateStyle, v => P.DateStyle = v);
        Note("Long: 12 November 2026 · Short: 12 Nov · ISO: 2026-11-12 · Numeric: your regional short date.");
        Check("_Uppercase date line", P.Uppercase, v => P.Uppercase = v);

        Section("Layout");
        Choice("A_lignment", ["Left", "Center", "Right"], P.Alignment, v => P.Alignment = v);
        scale = Range("Overall sca_le", .5, 2, P.Scale, .05, v => P.Scale = v, "0.00'×'");
        Note("You can also drag the clock’s lower-right corner while it is unlocked.");
        Range("Widget _opacity", .2, 1, P.Opacity, .05, v => P.Opacity = v, "0%");
    }

    private System.Threading.CancellationTokenSource? placeSearch;

    private void WeatherPage()
    {
        Section("Weather", "Current weather with your clock: an icon, the temperature and conditions, sunrise and sunset, and tonight's low and wind.");
        Check("Show weather", P.ShowWeather, v => P.ShowWeather = v, rebuild: true);
        Note($"Off by default. While it's on, Still downloads a forecast from {Weather.Provider} every 15 minutes. That's free and needs no account. Only the location below is sent.");
        var state = Copy(WeatherState.Status, 11.5); state.Margin = new Thickness(0, 4, 0, 0);
        if (P.ShowWeather) panel.Children.Add(state);

        Section("Location", "Weather for " + P.WeatherPlace + ".");
        var search = new TextBox { Text = "", MaxLength = 60, ToolTip = "Type a city or town, then press Enter" };
        var go = new Button { Content = "_Search", Margin = new Thickness(8, 0, 0, 0), Padding = new Thickness(18, 7, 18, 7) };
        var row = new DockPanel(); DockPanel.SetDock(go, Dock.Right); row.Children.Add(go); row.Children.Add(search);
        panel.Children.Add(new Label { Content = "Change _location", Target = search, Margin = new Thickness(0, 9, 0, 0) });
        AutomationProperties.SetName(search, "Search for a city or town");
        panel.Children.Add(row);
        var results = new StackPanel { Margin = new Thickness(0, 6, 0, 0) };
        var feedback = Copy("", 11.5);
        panel.Children.Add(results); panel.Children.Add(feedback);
        async void Find()
        {
            string query = search.Text.Trim();
            results.Children.Clear();
            if (query.Length < 2) { feedback.Text = "Type at least two letters of a city or town."; feedback.Foreground = Muted; return; }
            placeSearch?.Cancel(); placeSearch = new System.Threading.CancellationTokenSource();
            var token = placeSearch.Token;
            feedback.Text = "Searching…"; feedback.Foreground = Muted;
            try
            {
                using var client = Weather.CreateClient();
                var places = await Weather.SearchAsync(client, query, token);
                if (token.IsCancellationRequested) return;
                feedback.Text = places.Count == 0 ? $"No places found for “{query}”. Try a nearby larger town." : "Choose your location:";
                foreach (var place in places)
                {
                    var choose = new Button { Content = $"{place.Label}   ({place.Latitude:0.##}, {place.Longitude:0.##})", HorizontalContentAlignment = HorizontalAlignment.Left, Margin = new Thickness(0, 0, 0, 6) };
                    choose.Click += (_, _) =>
                    {
                        P.WeatherPlace = place.Label; P.WeatherLatitude = place.Latitude; P.WeatherLongitude = place.Longitude;
                        app.Apply(); ShowPage(page);
                    };
                    results.Children.Add(choose);
                }
            }
            catch (Exception e) when (e is System.Net.Http.HttpRequestException or System.Threading.Tasks.TaskCanceledException or System.Text.Json.JsonException)
            {
                if (!token.IsCancellationRequested) { feedback.Text = "Couldn't reach the place search. Check your connection and try again."; feedback.Foreground = Magenta; }
            }
        }
        go.Click += (_, _) => Find();
        search.KeyDown += (_, e) => { if (e.Key == Key.Enter) { Find(); e.Handled = true; } };

        Section("Show");
        Check("Location name (e.g. SYDNEY)", P.WeatherShowPlace, v => P.WeatherShowPlace = v);
        Check("Sunrise and sunset", P.WeatherSun, v => P.WeatherSun = v);
        Check("Tonight: conditions, low and wind", P.WeatherTonight, v => P.WeatherTonight = v);
        Choice("_Placement", Preferences.CalendarPlacements, P.WeatherPlacement, v => P.WeatherPlacement = v);
        Note("Below or to the right of the clock (and the calendar, if it's on). The weather uses your clock's font, colours and glow.");
        if (P.ShowWeather)
        {
            var refresh = new Button { Content = "_Refresh now", HorizontalAlignment = HorizontalAlignment.Left, Margin = new Thickness(0, 12, 0, 0) };
            refresh.Click += async (_, _) => { if (app.Forecasts != null) await app.Forecasts.RefreshAsync(); };
            panel.Children.Add(refresh);
        }
        Note($"Weather data by {Weather.Provider} (open-meteo.com), licensed CC BY 4.0.");
    }

    private void CalendarPage()
    {
        Section("Calendar", "An optional calendar that sits with your clock.");
        Check("Show calendar", P.ShowCalendar, v => P.ShowCalendar = v, rebuild: true);
        Section("Mode", "Pick a mode. Each card is a live preview of your clock with that calendar.");
        var gallery = new UniformGridCompat(3);
        foreach (var style in Preferences.CalendarStyles)
        {
            var look = new Preferences(); look.ImportTheme(P.ExportTheme());
            look.ShowCalendar = true; look.CalendarStyle = style; look.CalendarPlacement = "Below";
            var face = new ClockFace(); face.Update(look, DateTime.Now);
            bool active = P.ShowCalendar && P.CalendarStyle == style;
            var card = new Grid();
            card.RowDefinitions.Add(new RowDefinition { Height = new GridLength(130) }); card.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto }); card.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
            card.Children.Add(new Viewbox { Child = face, Stretch = Stretch.Uniform, Margin = new Thickness(4, 6, 4, 4) });
            var title = new TextBlock { Text = style.ToUpperInvariant(), FontFamily = Mono, FontSize = 11, Foreground = active ? Ui.StageAccent : Ui.StageMuted, HorizontalAlignment = HorizontalAlignment.Center, Margin = new Thickness(0, 4, 0, 0) };
            Grid.SetRow(title, 1); card.Children.Add(title);
            var hint = new TextBlock { Text = style switch { "Week" => "This week", "Strip" => "Every day in one row", _ => "The whole month" }, FontSize = 10.5, Foreground = Ui.StageMuted, HorizontalAlignment = HorizontalAlignment.Center, Margin = new Thickness(0, 2, 0, 2) };
            Grid.SetRow(hint, 2); card.Children.Add(hint);
            var button = new Button
            {
                Content = card, Margin = new Thickness(0, 0, 8, 8), Padding = new Thickness(6), HorizontalContentAlignment = HorizontalAlignment.Stretch,
                BorderBrush = active ? Accent : Line, BorderThickness = new Thickness(active ? 1.5 : 1),
                Background = active ? new SolidColorBrush(Color.FromRgb(8, 30, 44)) : new LinearGradientBrush(Color.FromRgb(8, 16, 30), Color.FromRgb(14, 10, 30), 45)
            };
            AutomationProperties.SetName(button, style + " calendar");
            button.Click += (_, _) => { P.CalendarStyle = style; P.ShowCalendar = true; app.Apply(); ShowPage(page); app.Clock.RestorePosition(); };
            gallery.Children.Add(button);
        }
        panel.Children.Add(gallery);
        Section("Layout");
        Choice("_Placement", Preferences.CalendarPlacements, P.CalendarPlacement, v => P.CalendarPlacement = v);
        Choice("Week _starts on", Preferences.WeekStarts, P.WeekStart, v => P.WeekStart = v);
        Note("Regional follows your language and region settings.");
        Check("Show week numbers", P.WeekNumbers, v => P.WeekNumbers = v);
        Check("Dim weekends", P.DimWeekends, v => P.DimWeekends = v);
        Check("Show days from other months", P.OtherMonthDays, v => P.OtherMonthDays = v);
        Note("Today is marked in the accent colour, and the calendar turns over at midnight. Month and day names follow your system language. The calendar uses the clock's font, colours, glow and surface, and stays when you switch presets.");
    }

    private void Effects()
    {
        Section("Glow");
        Check("_Neon glow", P.Glow, v => P.Glow = v);
        Range("Glow _strength", .1, 1, P.GlowStrength, .05, v => P.GlowStrength = v, "0%");
        Check("_Gradient text (text colour to accent)", P.Gradient, v => P.Gradient = v);

        Section("Motion");
        Choice("Seconds _indicator", Preferences.Indicators, P.SecondsIndicator, v => P.SecondsIndicator = v);
        Note("Bar sweeps across each minute. Segments light in 2-second steps. Dots marks every second.");
        Check("_Blink the time separator", P.BlinkSeparator, v => P.BlinkSeparator = v);

        Section("Frame & header");
        Choice("_Frame", Preferences.Frames, P.Frame, v => P.Frame = v);
        var caption = new TextBox { Text = P.Caption, MaxLength = 40 };
        Field("Header _caption", caption);
        caption.TextChanged += (_, _) => { if (syncing) return; P.Caption = caption.Text; app.Apply(); };
        Note("A short label above the time, such as SYS.CHRONO or HOME OFFICE. Leave empty to hide it.");
        Check("Show time _zone tag", P.ShowZone, v => P.ShowZone = v);

        Section("Surface");
        Choice("_Background", ["Transparent", "Card", "Solid"], P.Background, v => P.Background = v);
        ColorPicker("Surface _tint", P.SurfaceColor, v => P.SurfaceColor = v);
        Range("Surface o_pacity", .1, 1, P.BackgroundOpacity, .01, v => P.BackgroundOpacity = v, "0%");
        Range("Corner _radius", 0, 48, P.CornerRadius, 1, v => P.CornerRadius = v);
        Check("CRT _scanlines", P.Scanlines, v => P.Scanlines = v);
        Note("Scanlines appear on Card and Solid surfaces. Surface opacity affects the panel only; text stays crisp. There is no wallpaper blur.");
    }

    private void Desktop()
    {
        Section("Position & interaction");
        locked = Check("_Lock position", P.Locked, v => { P.Locked = v; if (!v) P.ClickThrough = false; SyncBehavior(); });
        clickThrough = Check("Enable _click-through while locked", P.ClickThrough, v => P.ClickThrough = v);
        clickThrough.IsEnabled = P.Locked;
        panel.Children.Add(Copy("Click-through sends mouse input to the windows behind the clock. Use the tray menu’s “Unlock and restore interaction” action to regain control."));
        topmost = Check("_Always on top", P.Topmost, v => P.Topmost = v);
        panel.Children.Add(Copy("Off by default. Still normally follows standard window stacking. It is not attached to the wallpaper: Windows + D may hide it. Use Show clock in the tray to restore it."));
        Section("Startup");
        // Windows decides the final state (the user or a policy can override it), so the box follows SyncBehavior.
        login = Check("_Launch Still when I sign in", P.LaunchAtLogin, v => _ = app.SetLoginAsync(v));
        login.IsEnabled = app.SignInChangeable;
        loginNote = Copy(SignInHelp());
        panel.Children.Add(loginNote);
        Section("Your displays");
        foreach (var d in NativeDesktop.Displays())
        {
            var button = new Button { Content = $"Move to {(d.Primary ? "primary display" : d.Name)}  ·  {d.DpiScale:0.##}×", Margin = new Thickness(0, 4, 0, 4) };
            button.Click += (_, _) => { P.Position = new SavedPosition(d.Name, 64, 64); app.Clock.RestorePosition(); app.Apply(); };
            panel.Children.Add(button);
        }
        panel.Children.Add(Copy("Position is remembered per saved display. If that display disconnects, Still moves to the primary display and stays within its working area."));
        Section("About Still", $"Still {AboutWindow.CurrentVersion.ToString(3)} · A futuristic desktop clock for Windows 11 by {Links.Author}\nOriginal WPF design inspired by HTML Clock for Plasma by Marcin Orlowski (MIT). See THIRD-PARTY-NOTICES.md for attribution.");
        var aboutButton = new Button { Content = "About and support…", HorizontalAlignment = HorizontalAlignment.Left };
        aboutButton.Click += (_, _) => app.OpenAbout();
        panel.Children.Add(aboutButton);
    }

    public string CurrentPage => page;
    public void Go(string name) { if (Pages.Contains(name)) ShowPage(name); }

    private void Advanced()
    {
        int behaviorStart = panel.Children.Count;
        Desktop();
        var behavior = new StackPanel();
        while (panel.Children.Count > behaviorStart) { var child = panel.Children[behaviorStart]; panel.Children.RemoveAt(behaviorStart); behavior.Children.Add(child); }
        panel.Children.Add(new Expander { Header = "Position & startup", Content = behavior, Margin = new Thickness(0, 0, 0, 0) });
        Section("Optional custom text", "Up to three lines of plain text with a small set of placeholders. Fonts, colours, effects, frame and indicator still apply.");
        Check("Use custom _template", P.Advanced, v => P.Advanced = v);
        var editor = new TextBox { Text = P.Template, AcceptsReturn = true, Height = 126, TextWrapping = TextWrapping.Wrap, VerticalScrollBarVisibility = ScrollBarVisibility.Auto, FontFamily = Mono, MaxLength = 240 };
        Field("_Layout text", editor);
        var validation = Copy("Template ready. Changes preview and save immediately."); validation.Margin = new Thickness(0, 8, 0, 14); panel.Children.Add(validation);
        editor.TextChanged += (_, _) =>
        {
            string? error = TemplateFormatter.Validate(editor.Text);
            validation.Text = error ?? "Template ready. Changes preview and save immediately.";
            validation.Foreground = error == null ? Accent : Magenta;
            if (error != null) return; // Last valid template remains active and saved.
            P.Template = editor.Text; app.Apply();
        };
        panel.Children.Add(Copy("Insert a placeholder at the cursor:"));
        var tokens = new WrapPanel { Margin = new Thickness(0, 8, 0, 8) };
        foreach (string token in TemplateFormatter.Tokens)
        {
            var button = new Button { Content = "{" + token + "}", FontFamily = Mono, FontSize = 11, Padding = new Thickness(9, 6, 9, 6), Margin = new Thickness(0, 0, 6, 6) };
            button.Click += (_, _) =>
            {
                string insert = "{" + token + "}";
                if (editor.Text.Length - editor.SelectionLength + insert.Length > editor.MaxLength)
                { validation.Text = "The template is limited to 240 characters."; return; }
                int start = editor.SelectionStart;
                editor.SelectedText = insert; editor.Select(start + insert.Length, 0); editor.Focus();
            };
            tokens.Children.Add(button);
        }
        panel.Children.Add(tokens);
        Section("Placeholder guide");
        panel.Children.Add(Copy("{time}  Hours and minutes; follows 12/24-hour and seconds settings.\n{hour}  Two-digit hour in the selected time format.\n{minute} / {second}  Two-digit minute / second.\n{ampm}  AM or PM in 12-hour mode; empty in 24-hour mode.\n{weekday}  Full weekday name.\n{date}  Day, full month and year.\n{day} / {month} / {year}  Two-digit day, full month, four-digit year.\n\nNames follow your Windows regional settings. The first line is large; the following lines use smaller secondary text."));
        Section("Simple by design");
        panel.Children.Add(Copy("Placeholders are case-sensitive. Unknown names, unmatched braces and more than three lines show a helpful error; the last valid template stays active. Limits: 240 characters and three lines.\n\nEverything else is literal text. There is no HTML, CSS, JavaScript, remote loading, command execution or expression evaluation."));
    }

    private sealed class UniformGridCompat : System.Windows.Controls.Primitives.UniformGrid
    { public UniformGridCompat(int columns) { Columns = columns; } }
}
