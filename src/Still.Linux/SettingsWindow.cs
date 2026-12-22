using Avalonia.Automation;
using Avalonia.Input;
using Avalonia.Layout;
using Avalonia.Threading;

namespace Still.Linux;

/// <summary>The Settings window: page list on the left, a live preview above the current page's controls.</summary>
public sealed partial class SettingsWindow : Window
{
    private static readonly string[] Pages = ["Theme", "Style", "Effects", "Calendar", "Weather", "Advanced"];
    private readonly ClockApplication app;
    private readonly ClockFace preview = new();
    private readonly StackPanel panel = new();
    private readonly ScrollViewer scroll = new();
    private readonly TextBlock status = new();
    private readonly Dictionary<string, Button> navigation = [];
    private string page = "Theme";
    private ToggleSwitch? locked, clickThrough, topmost;
    private ComboBox? layoutChoice;
    private Slider? scale;
    private bool syncing;
    private Preferences P => app.Preferences;

    public SettingsWindow(ClockApplication application)
    {
        app = application;
        Title = "Still settings";
        Icon = ClockApplication.AppIcon;
        var work = app.Clock.Screens.Primary?.WorkingArea ?? new PixelRect(0, 0, 1280, 900);
        double dip = app.Clock.Screens.Primary?.Scaling ?? 1;
        Width = Math.Min(900, work.Width / dip - 32);
        Height = Math.Min(780, work.Height / dip - 48);
        MinWidth = Math.Min(680, work.Width / dip - 32);
        MinHeight = Math.Min(480, work.Height / dip - 48);
        WindowStartupLocation = WindowStartupLocation.CenterScreen;
        Background = Ui.Window;

        var root = new Grid { ColumnDefinitions = new ColumnDefinitions("196,*") };
        Content = root;
        root.Children.Add(BuildSidebar());

        var main = new Grid { RowDefinitions = new RowDefinitions("Auto,*") };
        Grid.SetColumn(main, 1); root.Children.Add(main);
        var stage = new Border
        {
            Height = 220, Margin = new Thickness(28, 24, 28, 20), CornerRadius = new CornerRadius(8), Background = Ui.Stage,
            Child = new Viewbox { Child = preview, Stretch = Stretch.Uniform, StretchDirection = StretchDirection.DownOnly, Margin = new Thickness(20) }
        };
        main.Children.Add(stage);

        panel.Margin = new Thickness(28, 0, 28, 28);
        scroll.Content = panel; scroll.VerticalScrollBarVisibility = Avalonia.Controls.Primitives.ScrollBarVisibility.Auto; scroll.HorizontalScrollBarVisibility = Avalonia.Controls.Primitives.ScrollBarVisibility.Disabled;
        Grid.SetRow(scroll, 1); main.Children.Add(scroll);

        SizeChanged += (_, e) => stage.IsVisible = e.NewSize.Height >= 600;
        KeyDown += OnShortcut;
        app.Updated += OnUpdated;
        Closed += (_, _) => app.Updated -= OnUpdated;
        ShowPage(page); RefreshPreview(DateTime.Now);
    }

    private Border BuildSidebar()
    {
        var layout = new DockPanel { LastChildFill = false, Margin = new Thickness(12, 0, 12, 16) };
        var top = new StackPanel(); DockPanel.SetDock(top, Dock.Top); layout.Children.Add(top);
        top.Children.Add(new TextBlock { Text = "Still", FontSize = 20, FontWeight = FontWeight.SemiBold, Margin = new Thickness(12, 18, 0, 18) });
        for (int i = 0; i < Pages.Length; i++)
        {
            string name = Pages[i];
            var button = SidebarButton(name, () => ShowPage(name), $"{(OperatingSystem.IsMacOS() ? "Cmd" : "Ctrl")}+{i + 1}");
            top.Children.Add(button); navigation[name] = button;
        }

        var bottom = new StackPanel(); DockPanel.SetDock(bottom, Dock.Bottom); layout.Children.Add(bottom);
        bottom.Children.Add(SidebarButton("Show clock", app.Unlock, "Show the clock, unlock it and turn off click-through"));
        bottom.Children.Add(SidebarButton("About", () => app.OpenAbout(), "Version, updates and support (F1)"));
        bottom.Children.Add(SidebarButton("Buy me a coffee", () => AboutWindow.Open(Links.Coffee), Links.Coffee));
        status.FontSize = 12; status.Foreground = Ui.Muted; status.TextWrapping = TextWrapping.Wrap; status.Margin = new Thickness(12, 12, 4, 0);
        AutomationProperties.SetLiveSetting(status, AutomationLiveSetting.Polite);
        bottom.Children.Add(status);
        return new Border { Background = Ui.Titlebar, BorderBrush = Ui.Line, BorderThickness = new Thickness(0, 0, 1, 0), Child = layout };
    }

    private static Button SidebarButton(string text, Action action, string tip)
    {
        var button = new Button
        {
            Content = text, Background = Brushes.Transparent, BorderThickness = new Thickness(0), HorizontalAlignment = HorizontalAlignment.Stretch,
            HorizontalContentAlignment = HorizontalAlignment.Left, Padding = new Thickness(12, 8), Margin = new Thickness(0, 0, 0, 2)
        };
        ToolTip.SetTip(button, tip);
        button.Click += (_, _) => action();
        return button;
    }

    private void OnShortcut(object? sender, KeyEventArgs e)
    {
        if (e.Key == Key.Escape) { Close(); e.Handled = true; }
        if (e.Key == Key.F1) { app.OpenAbout(); e.Handled = true; }
        if (e.KeyModifiers is KeyModifiers.Control or KeyModifiers.Meta && e.Key >= Key.D1 && e.Key < Key.D1 + Pages.Length)
        { ShowPage(Pages[e.Key - Key.D1]); e.Handled = true; }
    }

    // Changes can also come from the clock's menu, the tray or a finished weather download.
    private void OnUpdated()
    {
        RefreshPreview(DateTime.Now); UpdateStatus(); SyncBehavior();
        if (weatherStatus != null) weatherStatus.Text = WeatherState.Status;
    }
    public void RefreshPreview(DateTime time)
    {
        preview.Update(P, time);
        if (scale != null && Math.Abs(scale.Value - P.Scale) > .001) { syncing = true; scale.Value = P.Scale; syncing = false; }
    }
    public void UpdateStatus() => status.Text = app.StartupNotice ?? app.InteractionNotice ?? app.Store.Notice ?? "Changes save automatically.";
    public void SyncBehavior()
    {
        syncing = true;
        if (locked != null) locked.IsChecked = P.Locked;
        if (clickThrough != null) { clickThrough.IsEnabled = P.Locked; clickThrough.IsChecked = P.ClickThrough; }
        if (topmost != null) topmost.IsChecked = P.Topmost;
        syncing = false;
    }

    public string CurrentPage => page;
    public void Go(string name) { if (Pages.Contains(name)) ShowPage(name); }

    private void ShowPage(string name)
    {
        double offset = name == page ? scroll.Offset.Y : 0;
        page = name; panel.Children.Clear(); locked = clickThrough = topmost = null; scale = null; layoutChoice = null; weatherStatus = null;
        foreach (var (key, button) in navigation)
        {
            button.Background = key == name ? Ui.SelectedTint : Brushes.Transparent;
            button.FontWeight = key == name ? FontWeight.SemiBold : FontWeight.Normal;
        }
        switch (name)
        {
            case "Theme": ThemePage(); break;
            case "Style": StylePage(); break;
            case "Effects": EffectsPage(); break;
            case "Calendar": CalendarPage(); break;
            case "Weather": WeatherPage(); break;
            default: AdvancedPage(); break;
        }
        UpdateStatus();
        // Rebuilding the page after a click keeps the reader's place.
        Dispatcher.UIThread.Post(() => scroll.Offset = new Vector(0, offset), DispatcherPriority.Background);
    }

    /// <summary>Rebuilds the page once the current control event has finished.</summary>
    private void RebuildPage(Action? then = null) => Dispatcher.UIThread.Post(() => { ShowPage(page); then?.Invoke(); });
}
