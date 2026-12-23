using System.Reflection;
using System.Threading;
using System.Windows.Threading;
using Microsoft.Win32;
using Forms = System.Windows.Forms;

namespace Still.App;

public partial class ClockApplication : Application
{
    public Preferences Preferences { get; private set; } = new();
    public SettingsStore Store { get; } = new(Environment.GetCommandLineArgs().Contains("--verify") ? Path.Combine(AppContext.BaseDirectory, "screenshots", "profile") : Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "Still"));
    public ClockWindow Clock { get; private set; } = null!;
    private SettingsWindow? settings;
    private Forms.NotifyIcon? tray;
    private System.Drawing.Icon? trayIcon;
    private Mutex? instance;
    private EventWaitHandle? openRequest;
    private const string OpenRequestName = "Local\\Still.Clock.OpenSettings";
    private const int AnyProcess = -1;
    private DispatcherTimer tick = null!, save = null!;
    private bool exiting;
    private bool started;
    public bool IsExiting => exiting;
    public event Action? Updated;
    public string? StartupNotice { get; private set; }

    protected override void OnStartup(StartupEventArgs e)
    {
        base.OnStartup(e);
        instance = new Mutex(true, e.Args.Contains("--verify") ? "Local\\Still.Clock.Verify" : "Local\\Still.Clock.SingleInstance", out bool first);
        if (!first && !e.Args.Contains("--verify") && AskRunningCopyToOpen()) { Shutdown(); return; }
        if (!first) { System.Windows.MessageBox.Show("Still is already running. Use its clock icon in the notification area to open Settings or unlock it.", "Still"); Shutdown(); return; }
        started = true;
        Preferences = Store.Load();
        if (e.Args.Contains("--verify")) Preferences.ApplyPreset("Flip");
        if (!AppFonts.IsAvailable(Preferences.Font)) Preferences.Font = "Segoe UI";
        // Windows owns the sign-in choice (StartupTask); read it rather than trusting a stale JSON preference.
        Preferences.LaunchAtLogin = false;
        if (!e.Args.Contains("--verify")) _ = RefreshSignInAsync();
        Ui.Apply(Resources, e.Args.Contains("--light") ? "Light" : Preferences.UiTheme);
        tick = new DispatcherTimer(DispatcherPriority.Background);
        tick.Tick += (_, _) => RefreshTime();
        save = new DispatcherTimer { Interval = TimeSpan.FromMilliseconds(450) };
        save.Tick += (_, _) => { save.Stop(); Store.Save(Preferences); settings?.UpdateStatus(); };
        Clock = new ClockWindow(this); MainWindow = Clock;
        if (!e.Args.Contains("--verify")) Forecasts = new WeatherService(this);
        CreateTray();
        Apply(); Clock.Show();
        RefreshTime(); // Apply() ran before the window was visible, so start the tick now.
        if (!e.Args.Contains("--verify")) ListenForSecondLaunch();
        SystemEvents.TimeChanged += SystemTimeChanged;
        SystemEvents.PowerModeChanged += PowerChanged;
        SystemEvents.DisplaySettingsChanged += DisplaysChanged;
        if (e.Args.Contains("--capture") || e.Args.Contains("--verify")) Dispatcher.BeginInvoke(() => CaptureScreenshots(), DispatcherPriority.ApplicationIdle);
        else if (e.Args.Contains("--settings") || !File.Exists(Store.FilePath) || Store.Notice != null) OpenSettings();
    }

    /// <summary>A second launch asks the running clock to unlock and show Settings, then exits.</summary>
    private static bool AskRunningCopyToOpen()
    {
        if (!EventWaitHandle.TryOpenExisting(OpenRequestName, out var request)) return false;
        using (request)
        {
            // This process was just started by the user, so it may pass on the right to come to the front.
            NativeDesktop.AllowSetForegroundWindow(AnyProcess);
            return request.Set();
        }
    }

    private void ListenForSecondLaunch()
    {
        openRequest = new EventWaitHandle(false, EventResetMode.AutoReset, OpenRequestName);
        ThreadPool.RegisterWaitForSingleObject(openRequest, (_, _) => Dispatcher.BeginInvoke(() => { if (!exiting) { Unlock(); OpenSettings(); } }), null, Timeout.Infinite, executeOnlyOnce: false);
    }

    public void RefreshTime()
    {
        if (exiting || Clock == null) return;
        tick.Stop();
        var now = DateTime.Now;
        if (Clock.IsVisible) Clock.Face.Update(Preferences, now);
        settings?.RefreshPreview(now);
        if (Clock.IsVisible || settings?.IsVisible == true)
        {
            tick.Interval = TemplateFormatter.NextUpdate(now, Preferences);
            tick.Start();
        }
    }

    public void Apply()
    {
        Preferences.Normalize();
        Clock.Apply(DateTime.Now);
        RefreshTime(); SaveSoon(); Forecasts?.Sync(); Updated?.Invoke();
    }
    public void SaveSoon() { if (save == null) return; save.Stop(); save.Start(); }

    // ---- Weather: downloads only while the panel is on ----
    internal WeatherService? Forecasts { get; private set; }
    /// <summary>A new forecast or status arrived: redraw the clock and refresh Settings.</summary>
    public void WeatherChanged()
    {
        if (exiting || Clock == null) return;
        Clock.Apply(DateTime.Now); RefreshTime(); Updated?.Invoke();
    }
    public void OpenSettings()
    {
        if (settings == null)
        {
            settings = new SettingsWindow(this);
            settings.Closed += (_, _) => { settings = null; RefreshTime(); };
        }
        settings.Show(); settings.WindowState = WindowState.Normal; settings.Activate(); RefreshTime();
    }

    private AboutWindow? about;
    public void OpenAbout()
    {
        if (about == null)
        {
            about = new AboutWindow();
            about.Closed += (_, _) => about = null;
            if (settings?.IsVisible == true) about.Owner = settings;
        }
        about.Show(); about.Activate();
    }

    /// <summary>Re-reads the Dark/Light/System choice; open windows are rebuilt when the palette changes.</summary>
    public void ApplyUiTheme(bool force = false, string? page = null)
    {
        bool changed = Ui.Apply(Resources, Preferences.UiTheme);
        if (!changed && !force) return;
        if (settings != null)
        {
            string current = page ?? settings.CurrentPage;
            var bounds = new Rect(settings.Left, settings.Top, settings.Width, settings.Height);
            var state = settings.WindowState;
            settings.Close();
            OpenSettings();
            settings!.Left = bounds.Left; settings.Top = bounds.Top; settings.Width = bounds.Width; settings.Height = bounds.Height; settings.WindowState = state;
            settings.Go(current);
        }
        if (about != null) { about.Close(); OpenAbout(); }
    }

    public void Unlock()
    {
        Preferences.ClickThrough = false; Preferences.Locked = false;
        if (!Clock.IsVisible) Clock.Show();
        Clock.WindowState = WindowState.Normal;
        Apply(); Clock.RestorePosition(); settings?.SyncBehavior();
    }
    public void ToggleVisibility()
    {
        if (Clock.IsVisible && Clock.WindowState != WindowState.Minimized) Clock.Hide(); else { Clock.Show(); Clock.WindowState = WindowState.Normal; Clock.RestorePosition(); }
        RefreshTime();
    }
    public void Reset()
    {
        var position = Preferences.Position; var uiTheme = Preferences.UiTheme;
        Preferences = Preferences.CreateDefault(); Preferences.Position = position; Preferences.UiTheme = uiTheme;
        Apply(); Clock.RestorePosition();
        _ = SetLoginAsync(false); // defaults turn launch at sign-in off (if Windows allows it)
    }

    private void CreateTray()
    {
        using var stream = GetResourceStream(new Uri("pack://application:,,,/still.ico")).Stream;
        trayIcon = new System.Drawing.Icon(stream);
        tray = new Forms.NotifyIcon { Icon = trayIcon, Text = "Still", Visible = true };
        var menu = new Forms.ContextMenuStrip();
        menu.Items.Add("Settings…", null, (_, _) => Dispatcher.Invoke(OpenSettings));
        var show = menu.Items.Add("Hide clock", null, (_, _) => Dispatcher.Invoke(ToggleVisibility));
        var locked = menu.Items.Add("Lock position", null, (_, _) => Dispatcher.Invoke(() =>
        {
            if (Preferences.Locked) Unlock(); else { Preferences.Locked = true; Apply(); settings?.SyncBehavior(); }
        }));
        menu.Items.Add("Unlock and restore interaction", null, (_, _) => Dispatcher.Invoke(Unlock));
        menu.Items.Add(new Forms.ToolStripSeparator());
        menu.Items.Add("About Still…", null, (_, _) => Dispatcher.Invoke(OpenAbout));
        menu.Items.Add("Buy Me a Coffee…", null, (_, _) => Dispatcher.Invoke(() => AboutWindow.Open(Links.Coffee)));
        menu.Items.Add(new Forms.ToolStripSeparator());
        menu.Items.Add("Exit Still", null, (_, _) => Dispatcher.Invoke(ExitApp));
        menu.Opening += (_, _) => { show.Text = Clock.IsVisible && Clock.WindowState != WindowState.Minimized ? "Hide clock" : "Show clock"; locked.Text = Preferences.Locked ? "Unlock position" : "Lock position"; };
        tray.ContextMenuStrip = menu;
        tray.DoubleClick += (_, _) => Dispatcher.Invoke(OpenSettings);
    }
    public void RestoreTray() { if (tray != null) { tray.Visible = false; tray.Visible = true; } }
    private void SystemTimeChanged(object? sender, EventArgs e) => Dispatcher.BeginInvoke(() => { TimeZoneInfo.ClearCachedData(); RefreshTime(); });
    private void PowerChanged(object sender, PowerModeChangedEventArgs e) => Dispatcher.BeginInvoke(() => { TimeZoneInfo.ClearCachedData(); RefreshTime(); });
    private void DisplaysChanged(object? sender, EventArgs e) => Dispatcher.BeginInvoke(() => { Clock.RestorePosition(); RefreshTime(); });

    // ---- Launch at sign-in: the package's StartupTask (see SignInLaunch) ----
    /// <summary>False when the user or a policy controls the setting, or Still isn't installed as a package.</summary>
    public bool SignInChangeable { get; private set; }

    /// <summary>Reads Windows' current choice; the user can change it in Settings > Apps > Startup at any time.</summary>
    public async System.Threading.Tasks.Task RefreshSignInAsync() => ShowSignIn(await SignInLaunch.GetAsync());

    public async System.Threading.Tasks.Task SetLoginAsync(bool enabled) => ShowSignIn(await SignInLaunch.SetAsync(enabled));

    private void ShowSignIn(SignInLaunch.State state)
    {
        Preferences.LaunchAtLogin = state.Enabled;
        SignInChangeable = state.CanChange;
        StartupNotice = state.Notice;
        SaveSoon(); settings?.SyncBehavior(); settings?.UpdateStatus();
    }

    public void ExitApp()
    {
        if (exiting) return;
        Clock.CapturePosition(); Store.Save(Preferences); exiting = true;
        tick.Stop(); save.Stop(); Shutdown();
    }
    protected override void OnExit(ExitEventArgs e)
    {
        if (started) Store.Save(Preferences);
        SystemEvents.TimeChanged -= SystemTimeChanged; SystemEvents.PowerModeChanged -= PowerChanged; SystemEvents.DisplaySettingsChanged -= DisplaysChanged;
        tray?.Dispose(); trayIcon?.Dispose(); openRequest?.Dispose(); instance?.Dispose(); base.OnExit(e);
    }

    protected override void OnSessionEnding(SessionEndingCancelEventArgs e)
    {
        exiting = true; Clock.CapturePosition(); Store.Save(Preferences); base.OnSessionEnding(e);
    }

    private void CaptureScreenshots()
    {
        string dir = Path.Combine(AppContext.BaseDirectory, "screenshots"); Directory.CreateDirectory(dir);
        // Every preset, plus Flip with always-on-top on (it shows a pin) and in 12-hour time.
        var renders = Preferences.Presets.Select(name => (name, file: "preset-" + name.ToLowerInvariant().Replace(' ', '-'), extra: ""))
            .Append(("Flip", "flip-pinned-12h", "pinned")).Append(("Flip Light", "flip-light-calendar", "calendar")).Append(("Neon", "weather-neon", "weather")).Append(("Flip Light", "weather-flip-light", "weather-right"));
        // A fixed sample forecast, so the weather renders never depend on the network.
        var sampleWeather = new WeatherReport(25.5, 2, true, new DateTime(2026, 11, 12, 5, 37, 0), new DateTime(2026, 11, 12, 19, 59, 0), 61, 21.6, 12.4, "NNE", "Sydney", new DateTime(2026, 11, 12, 9, 40, 0));
        foreach (var (preset, file, extra) in renders)
        {
            var p = new Preferences(); p.ApplyPreset(preset);
            if (extra == "pinned") { p.Topmost = true; p.Hour24 = false; }
            if (extra == "calendar") p.ShowCalendar = true;
            if (extra.StartsWith("weather")) { p.ShowWeather = true; p.WeatherPlacement = extra == "weather-right" ? "Right" : "Below"; WeatherState.Set(sampleWeather, "Sample forecast"); }
            var face = new ClockFace(); face.Update(p, new DateTime(2026, 11, 12, 9, 41, 28));
            var background = new Border { Background = Ui.Stage, Padding = new Thickness(48), Child = face };
            background.Measure(new Size(double.PositiveInfinity, double.PositiveInfinity)); background.Arrange(new Rect(background.DesiredSize)); background.UpdateLayout();
            SaveVisual(background, Path.Combine(dir, file + ".png"));
        }
        OpenSettings(); settings!.UpdateLayout();
        foreach (string page in new[] { "Style", "Effects", "Calendar", "Weather", "Advanced", "Theme" })
        {
            Preferences.ShowCalendar = false; Preferences.ShowWeather = page == "Weather"; Preferences.WeatherPlacement = "Right";
            Apply(); settings.Go(page); settings.UpdateLayout();
            SaveVisual((FrameworkElement)settings.Content, Path.Combine(dir, page == "Theme" ? "settings.png" : $"settings-{page.ToLowerInvariant()}.png"));
        }
        // The same window with a calendar and weather in the preview.
        Preferences.ApplyPreset("Poster"); Preferences.ShowCalendar = Preferences.ShowWeather = true;
        Preferences.CalendarStyle = "Week"; Preferences.WeatherPlacement = "Right";
        Apply(); settings.Go("Theme"); settings.UpdateLayout();
        SaveVisual((FrameworkElement)settings.Content, Path.Combine(dir, "settings-overview.png"));
        OpenAbout(); about!.UpdateLayout();
        SaveVisual(about.Content as FrameworkElement ?? about, Path.Combine(dir, "about.png"));
        if (Environment.GetCommandLineArgs().Contains("--verify")) { ExitApp(); return; }
        System.Windows.MessageBox.Show("Screenshots saved to " + dir, "Still");
    }
    private static void SaveVisual(FrameworkElement element, string path)
    {
        var bitmap = new System.Windows.Media.Imaging.RenderTargetBitmap((int)Math.Ceiling(element.ActualWidth * 1.5), (int)Math.Ceiling(element.ActualHeight * 1.5), 144, 144, PixelFormats.Pbgra32);
        bitmap.Render(element);
        var encoder = new System.Windows.Media.Imaging.PngBitmapEncoder(); encoder.Frames.Add(System.Windows.Media.Imaging.BitmapFrame.Create(bitmap));
        using var file = File.Create(path); encoder.Save(file);
    }
}
