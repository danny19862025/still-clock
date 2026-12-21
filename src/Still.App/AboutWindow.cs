using System.Net.Http;
using System.Threading;
using System.Threading.Tasks;
using System.Diagnostics;
using System.Windows.Automation;
using System.Windows.Input;
using VectorPath = System.Windows.Shapes.Path;

namespace Still.App;

/// <summary>About Still: who made it, the GitHub repository, Buy Me a Coffee, and an on-demand update check.</summary>
public sealed class AboutWindow : Window
{
    public static Version CurrentVersion => typeof(AboutWindow).Assembly.GetName().Version is { } v ? new Version(v.Major, v.Minor, Math.Max(0, v.Build)) : new Version(0, 0, 0);

    private readonly ClockApplication app;
    private readonly TextBlock updateStatus = new();
    private readonly Button check = new();
    private readonly Button install = new();
    private readonly ProgressBar progress = new();
    private ReleaseInfo? latest;
    private CancellationTokenSource? busy;

    public AboutWindow(ClockApplication application, bool checkNow = false)
    {
        app = application;
        Style = (Style)Application.Current.FindResource(typeof(Window));
        Title = "About Still";
        Icon = System.Windows.Media.Imaging.BitmapFrame.Create(new Uri("pack://application:,,,/still.ico"));
        WindowStyle = WindowStyle.None; ResizeMode = ResizeMode.NoResize;
        WindowFrame.Apply(this, resizable: false);
        SizeToContent = SizeToContent.Height; Width = 480;
        WindowStartupLocation = WindowStartupLocation.CenterScreen;
        FontFamily = Ui.Font;
        Background = Ui.Window;
        // The window border comes from WindowFrame (DWM), so no WPF border is drawn here.

        var root = new Grid { Background = Ui.Window };
        Content = root;
        root.MouseLeftButtonDown += (_, e) => { if (e.ButtonState == MouseButtonState.Pressed) DragMove(); };
        var body = new StackPanel { Margin = new Thickness(32, 32, 32, 28) };
        root.Children.Add(body);
        var close = Ui.WindowButton("\uE8BB", "Close", Close);
        close.HorizontalAlignment = HorizontalAlignment.Right;
        root.Children.Add(close);

        body.Children.Add(Identity());
        body.Children.Add(new TextBlock
        {
            Text = "A desktop clock for Windows, Linux and macOS. No account and no tracking. Still goes online only when you check for updates (GitHub) or turn on weather (Open-Meteo).",
            TextWrapping = TextWrapping.Wrap, LineHeight = 21, Margin = new Thickness(0, 20, 0, 24)
        });
        body.Children.Add(Updates());

        var links = new WrapPanel { Margin = new Thickness(0, 24, 0, 0) };
        links.Children.Add(LinkButton("Source code", Links.Repository));
        links.Children.Add(LinkButton("Report a problem", Links.Issues));
        links.Children.Add(LinkButton("Buy me a coffee", Links.Coffee));
        body.Children.Add(links);
        body.Children.Add(new TextBlock { Text = "MIT licence. Inspired by HTML Clock for Plasma by Marcin Orlowski.", Foreground = Ui.Muted, FontSize = 12, Margin = new Thickness(0, 16, 0, 0), TextWrapping = TextWrapping.Wrap });

        PreviewKeyDown += (_, e) => { if (e.Key == Key.Escape) { Close(); e.Handled = true; } };
        Closed += (_, _) => busy?.Cancel();
        Loaded += async (_, _) => { check.Focus(); if (checkNow) await CheckAsync(); };
    }

    private static StackPanel Identity()
    {
        var identity = new StackPanel { Orientation = Orientation.Horizontal };
        identity.Children.Add(ClockBadge(52));
        var text = new StackPanel { Margin = new Thickness(16, 0, 0, 0), VerticalAlignment = VerticalAlignment.Center };
        text.Children.Add(new TextBlock { Text = "Still", FontSize = 24, FontWeight = FontWeights.SemiBold });
        text.Children.Add(new TextBlock { Text = $"Version {CurrentVersion.ToString(3)}, by {Links.Author}", FontSize = 13, Foreground = Ui.Muted });
        identity.Children.Add(text);
        return identity;
    }

    private StackPanel Updates()
    {
        var updates = new StackPanel();
        var row = new WrapPanel();
        check.Content = "Check for _updates"; check.Margin = new Thickness(0, 0, 8, 8);
        check.Click += async (_, _) => await CheckAsync();
        row.Children.Add(check);
        install.Visibility = Visibility.Collapsed; install.Margin = new Thickness(0, 0, 8, 8);
        install.BorderBrush = Ui.Accent;
        install.Click += async (_, _) => await InstallAsync();
        row.Children.Add(install);
        row.Children.Add(LinkButton("Releases", Links.Releases));
        updates.Children.Add(row);
        progress.Height = 3; progress.Minimum = 0; progress.Maximum = 1; progress.Visibility = Visibility.Collapsed; progress.Margin = new Thickness(0, 0, 0, 8);
        progress.Foreground = Ui.Accent; progress.Background = Ui.Line; progress.BorderThickness = new Thickness(0);
        updates.Children.Add(progress);
        updateStatus.Text = "Checks GitHub for a newer version.";
        updateStatus.Foreground = Ui.Muted; updateStatus.TextWrapping = TextWrapping.Wrap; updateStatus.FontSize = 13;
        AutomationProperties.SetLiveSetting(updateStatus, AutomationLiveSetting.Polite);
        updates.Children.Add(updateStatus);
        return updates;
    }

    private static Button LinkButton(string text, string url)
    {
        var button = new Button { Content = text, ToolTip = url, Margin = new Thickness(0, 0, 8, 8) };
        AutomationProperties.SetName(button, text + " (opens in your browser)");
        AutomationProperties.SetHelpText(button, url);
        button.Click += (_, _) => Open(url);
        return button;
    }

    /// <summary>Opens a link in the default browser. Only fixed https links from <see cref="Links"/> are passed here.</summary>
    public static void Open(string url)
    {
        if (!url.StartsWith("https://", StringComparison.Ordinal)) return;
        try { Process.Start(new ProcessStartInfo(url) { UseShellExecute = true }); }
        catch (Exception e) when (e is System.ComponentModel.Win32Exception or InvalidOperationException) { }
    }

    internal async Task CheckAsync()
    {
        if (busy != null && !check.IsEnabled) return;
        busy?.Cancel(); busy = new CancellationTokenSource();
        check.IsEnabled = false; install.Visibility = Visibility.Collapsed; latest = null;
        SetStatus("Checking GitHub for the latest release…", false);
        try
        {
            using var client = UpdateChecker.CreateClient();
            var release = await UpdateChecker.CheckAsync(client, busy.Token);
            SetStatus(UpdateChecker.Summary(release, CurrentVersion), false);
            if (UpdateChecker.IsNewer(release.Version, CurrentVersion))
            {
                latest = release;
                bool canInstall = release.InstallerUrl != null && release.ChecksumsUrl != null && ClockApplication.IsInstalledCopy;
                install.Content = canInstall ? $"_Download and install {release.Version.ToString(3)}" : "_Open download page";
                install.Visibility = Visibility.Visible;
                if (!ClockApplication.IsInstalledCopy) SetStatus(UpdateChecker.Summary(release, CurrentVersion) + " This is a portable copy, so download the new ZIP from the release page.", false);
            }
        }
        catch (OperationCanceledException) when (busy.IsCancellationRequested) { }
        catch (Exception e) when (e is HttpRequestException or TaskCanceledException or FormatException or System.Text.Json.JsonException)
        {
            SetStatus("Couldn't reach GitHub. " + (e is HttpRequestException { Message.Length: > 0 } h && h.Message.StartsWith("GitHub") ? h.Message : "Check your connection and try again, or open Releases."), true);
        }
        finally { check.IsEnabled = true; }
    }

    private async Task InstallAsync()
    {
        if (latest == null) return;
        if (latest.InstallerUrl == null || latest.ChecksumsUrl == null || !ClockApplication.IsInstalledCopy) { Open(latest.PageUrl); return; }
        busy?.Cancel(); busy = new CancellationTokenSource();
        check.IsEnabled = install.IsEnabled = false;
        progress.Value = 0; progress.Visibility = Visibility.Visible;
        SetStatus($"Downloading Still {latest.Version.ToString(3)}…", false);
        try
        {
            using var client = UpdateChecker.CreateClient();
            string folder = System.IO.Path.Combine(System.IO.Path.GetTempPath(), "Still-update");
            string path = await UpdateChecker.DownloadVerifiedInstallerAsync(client, latest, folder, new Progress<double>(v => progress.Value = v), busy.Token);
            SetStatus("Checksum verified. Still will close, update and reopen in a few seconds.", false);
            await Task.Delay(900);
            app.InstallUpdate(path);
        }
        catch (OperationCanceledException) when (busy.IsCancellationRequested) { }
        catch (Exception e) when (e is HttpRequestException or TaskCanceledException or InvalidOperationException or IOException or UnauthorizedAccessException or System.ComponentModel.Win32Exception)
        {
            SetStatus("The update didn't finish: " + e.Message + " You can download it from Releases instead.", true);
            check.IsEnabled = install.IsEnabled = true; progress.Visibility = Visibility.Collapsed;
        }
    }

    private void SetStatus(string text, bool problem)
    {
        updateStatus.Text = text;
        updateStatus.Foreground = problem ? Ui.Warning : Ui.Ink;
    }

    /// <summary>A vector version of the app icon: clock hands in a plain ring on a flat tile.</summary>
    private static Viewbox ClockBadge(double size)
    {
        var canvas = new Canvas { Width = 64, Height = 64 };
        canvas.Children.Add(new System.Windows.Shapes.Rectangle { Width = 64, Height = 64, RadiusX = 14, RadiusY = 14, Fill = Ui.Solid("#2A2A2A") });
        var ring = new System.Windows.Shapes.Ellipse { Width = 42, Height = 42, Stroke = Ui.Solid("#F1F1F0"), StrokeThickness = 4 };
        Canvas.SetLeft(ring, 11); Canvas.SetTop(ring, 11); canvas.Children.Add(ring);
        canvas.Children.Add(Hand("M32 32V20", "#F1F1F0"));
        canvas.Children.Add(Hand("M32 32H41", "#E8A92C"));
        return new Viewbox { Child = canvas, Width = size, Height = size };
    }

    private static VectorPath Hand(string path, string color) =>
        new() { Data = Geometry.Parse(path), Stroke = Ui.Solid(color), StrokeThickness = 4, StrokeStartLineCap = PenLineCap.Round, StrokeEndLineCap = PenLineCap.Round };
}
