using System.Windows.Automation;
using System.Windows.Input;

namespace Still.App;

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
    private CheckBox? locked, clickThrough, topmost, login;
    private TextBlock? loginNote;
    private ComboBox? layoutChoice;
    private Slider? scale;
    private bool syncing;
    private Preferences P => app.Preferences;

    public SettingsWindow(ClockApplication application)
    {
        app = application;
        Style = (Style)Application.Current.FindResource(typeof(Window));
        Title = "Still settings";
        Width = Math.Min(900, SystemParameters.WorkArea.Width - 32);
        Height = Math.Min(780, SystemParameters.WorkArea.Height - 32);
        MinWidth = Math.Min(680, SystemParameters.WorkArea.Width - 32);
        MinHeight = Math.Min(480, SystemParameters.WorkArea.Height - 32);
        WindowStartupLocation = WindowStartupLocation.CenterScreen;
        Icon = System.Windows.Media.Imaging.BitmapFrame.Create(new Uri("pack://application:,,,/still.ico"));
        WindowStyle = WindowStyle.None;
        ResizeMode = ResizeMode.CanResizeWithGrip;
        WindowFrame.Apply(this, resizable: true);
        FontFamily = Ui.Font;

        var root = new Grid { Background = Ui.Window };
        root.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(196) });
        root.ColumnDefinitions.Add(new ColumnDefinition());
        Content = root;
        root.Children.Add(BuildSidebar());

        var main = new Grid();
        main.RowDefinitions.Add(new RowDefinition { Height = new GridLength(44) });
        main.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
        main.RowDefinitions.Add(new RowDefinition());
        Grid.SetColumn(main, 1); root.Children.Add(main);

        var titlebar = new Grid { Background = Brushes.Transparent };
        titlebar.Children.Add(WindowButtons());
        titlebar.MouseLeftButtonDown += DragWindow;
        main.Children.Add(titlebar);

        var stage = new Border
        {
            Height = 220, Margin = new Thickness(28, 0, 28, 20), CornerRadius = new CornerRadius(8), Background = Ui.Stage,
            Child = new Viewbox { Child = preview, Stretch = Stretch.Uniform, StretchDirection = StretchDirection.DownOnly, Margin = new Thickness(20) }
        };
        Grid.SetRow(stage, 1); main.Children.Add(stage);

        panel.Margin = new Thickness(28, 0, 16, 28);
        scroll.Content = panel; scroll.VerticalScrollBarVisibility = ScrollBarVisibility.Auto; scroll.HorizontalScrollBarVisibility = ScrollBarVisibility.Disabled;
        Grid.SetRow(scroll, 2); main.Children.Add(scroll);

        SizeChanged += (_, _) => stage.Visibility = ActualHeight < 600 ? Visibility.Collapsed : Visibility.Visible;
        PreviewKeyDown += OnShortcut;
        app.Updated += OnUpdated;
        Closed += (_, _) => app.Updated -= OnUpdated;
        ShowPage(page); RefreshPreview(DateTime.Now);
    }

    private Border BuildSidebar()
    {
        var layout = new DockPanel { LastChildFill = false, Margin = new Thickness(12, 0, 12, 16) };
        var sidebar = new Border { Background = Ui.Titlebar, BorderBrush = Ui.Line, BorderThickness = new Thickness(0, 0, 1, 0), Child = layout };
        sidebar.MouseLeftButtonDown += DragWindow;

        var top = new StackPanel(); DockPanel.SetDock(top, Dock.Top); layout.Children.Add(top);
        top.Children.Add(new TextBlock { Text = "Still", FontSize = 20, FontWeight = FontWeights.SemiBold, Margin = new Thickness(12, 18, 0, 18) });
        foreach (string name in Pages)
        {
            var button = SidebarButton(name, () => ShowPage(name));
            top.Children.Add(button); navigation[name] = button;
        }

        var bottom = new StackPanel(); DockPanel.SetDock(bottom, Dock.Bottom); layout.Children.Add(bottom);
        bottom.Children.Add(SidebarButton("Show clock", app.Unlock, "Show the clock, unlock it and turn off click-through"));
        bottom.Children.Add(SidebarButton("About", () => app.OpenAbout(), "Version and support (F1)"));
        bottom.Children.Add(SidebarButton("Buy me a coffee", () => AboutWindow.Open(Links.Coffee), Links.Coffee));
        status.FontSize = 12; status.Foreground = Ui.Muted; status.TextWrapping = TextWrapping.Wrap; status.Margin = new Thickness(12, 12, 4, 0);
        AutomationProperties.SetLiveSetting(status, AutomationLiveSetting.Polite);
        bottom.Children.Add(status);
        return sidebar;
    }

    private static Button SidebarButton(string text, Action action, string? tip = null)
    {
        var button = new Button
        {
            Content = text, Background = Brushes.Transparent, BorderThickness = new Thickness(0), ToolTip = tip,
            HorizontalContentAlignment = HorizontalAlignment.Left, Padding = new Thickness(12, 8, 12, 8), Margin = new Thickness(0, 0, 0, 2)
        };
        button.Click += (_, _) => action();
        return button;
    }

    private StackPanel WindowButtons()
    {
        var buttons = new StackPanel { Orientation = Orientation.Horizontal, HorizontalAlignment = HorizontalAlignment.Right };
        buttons.Children.Add(Ui.WindowButton("\uE921", "Minimize", () => WindowState = WindowState.Minimized));
        buttons.Children.Add(Ui.WindowButton("\uE922", "Maximize", ToggleMaximized));
        buttons.Children.Add(Ui.WindowButton("\uE8BB", "Close", Close));
        return buttons;
    }

    private void ToggleMaximized() => WindowState = WindowState == WindowState.Maximized ? WindowState.Normal : WindowState.Maximized;

    private void DragWindow(object sender, MouseButtonEventArgs e)
    {
        if (e.ClickCount == 2) ToggleMaximized();
        else if (e.ButtonState == MouseButtonState.Pressed) DragMove();
    }

    private void OnShortcut(object sender, KeyEventArgs e)
    {
        if (e.Key == Key.Escape) { Close(); e.Handled = true; }
        if (e.Key == Key.F1) { app.OpenAbout(); e.Handled = true; }
        if (Keyboard.Modifiers == ModifierKeys.Control && e.Key >= Key.D1 && e.Key < Key.D1 + Pages.Length)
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
    public void UpdateStatus() => status.Text = app.StartupNotice ?? app.Store.Notice ?? "Changes save automatically.";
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

    public string CurrentPage => page;
    public void Go(string name) { if (Pages.Contains(name)) ShowPage(name); }

    private void ShowPage(string name)
    {
        double offset = name == page ? scroll.VerticalOffset : 0;
        page = name; panel.Children.Clear(); locked = clickThrough = topmost = login = null; loginNote = null; scale = null; layoutChoice = null; weatherStatus = null;
        foreach (var (key, button) in navigation)
        {
            button.Background = key == name ? Ui.SelectedTint : Brushes.Transparent;
            button.FontWeight = key == name ? FontWeights.SemiBold : FontWeights.Normal;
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
        scroll.UpdateLayout(); scroll.ScrollToVerticalOffset(offset);
    }

    /// <summary>Rebuilds the page once the current control event has finished.</summary>
    private void RebuildPage(Action? then = null) => Dispatcher.BeginInvoke(() => { ShowPage(page); then?.Invoke(); });
}
