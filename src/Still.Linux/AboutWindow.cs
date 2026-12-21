using System.Net.Http;
using System.Threading;
using System.Threading.Tasks;
using Avalonia.Automation;
using Avalonia.Controls.Shapes;
using Avalonia.Input;
using Avalonia.Layout;
using VectorPath = Avalonia.Controls.Shapes.Path;

namespace Still.Linux;

/// <summary>About Still: who made it, the GitHub repository, Buy Me a Coffee, and an on-demand update check.</summary>
public sealed class AboutWindow : Window
{
    public static Version CurrentVersion => typeof(AboutWindow).Assembly.GetName().Version is { } v ? new Version(v.Major, v.Minor, Math.Max(0, v.Build)) : new Version(0, 0, 0);

    private readonly TextBlock updateStatus = new();
    private readonly Button check = new();
    private readonly Button download = new();
    private ReleaseInfo? latest;
    private CancellationTokenSource? busy;

    public AboutWindow(bool checkNow = false)
    {
        Title = "About Still";
        Icon = ClockApplication.AppIcon;
        Width = 480; SizeToContent = SizeToContent.Height; CanResize = false;
        WindowStartupLocation = WindowStartupLocation.CenterScreen;
        Background = Ui.Window;

        var body = new StackPanel { Margin = new Thickness(32, 28) };
        Content = body;
        body.Children.Add(Identity());
        body.Children.Add(new TextBlock
        {
            Text = "A desktop clock for Windows, Linux and macOS. No account and no tracking. Still goes online only when you check for updates (GitHub) or turn on weather (Open-Meteo).",
            TextWrapping = TextWrapping.Wrap, Foreground = Ui.Ink, LineHeight = 21, Margin = new Thickness(0, 20, 0, 24)
        });
        body.Children.Add(Updates());

        var links = new WrapPanel { Margin = new Thickness(0, 24, 0, 0) };
        links.Children.Add(LinkButton("Source code", Links.Repository));
        links.Children.Add(LinkButton("Report a problem", Links.Issues));
        links.Children.Add(LinkButton("Buy me a coffee", Links.Coffee));
        body.Children.Add(links);
        body.Children.Add(new TextBlock { Text = "MIT licence. Inspired by HTML Clock for Plasma by Marcin Orlowski. Bundled fonts use the SIL Open Font License.", Foreground = Ui.Muted, FontSize = 12, Margin = new Thickness(0, 16, 0, 0), TextWrapping = TextWrapping.Wrap });

        KeyDown += (_, e) => { if (e.Key == Key.Escape) { Close(); e.Handled = true; } };
        Closed += (_, _) => busy?.Cancel();
        Opened += async (_, _) => { check.Focus(); if (checkNow) await CheckAsync(); };
    }

    private static StackPanel Identity()
    {
        var identity = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 16 };
        identity.Children.Add(ClockBadge(52));
        var text = new StackPanel { VerticalAlignment = VerticalAlignment.Center };
        text.Children.Add(new TextBlock { Text = "Still", FontSize = 24, FontWeight = FontWeight.SemiBold, Foreground = Ui.Ink });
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
        download.IsVisible = false; download.Margin = new Thickness(0, 0, 8, 8); download.BorderBrush = Ui.Accent;
        download.Click += (_, _) => { if (latest != null) Open(latest.PageUrl); };
        row.Children.Add(download);
        row.Children.Add(LinkButton("Releases", Links.Releases));
        updates.Children.Add(row);
        updateStatus.Text = "Checks GitHub for a newer version."; updateStatus.Foreground = Ui.Muted; updateStatus.TextWrapping = TextWrapping.Wrap; updateStatus.FontSize = 13;
        AutomationProperties.SetLiveSetting(updateStatus, AutomationLiveSetting.Polite);
        updates.Children.Add(updateStatus);
        return updates;
    }

    private static Button LinkButton(string text, string url)
    {
        var button = new Button { Content = text, Margin = new Thickness(0, 0, 8, 8) };
        ToolTip.SetTip(button, url);
        AutomationProperties.SetName(button, text + " (opens in your browser)");
        button.Click += (_, _) => Open(url);
        return button;
    }

    /// <summary>Opens a fixed https link with the desktop's default browser.</summary>
    public static void Open(string url)
    {
        if (!url.StartsWith("https://", StringComparison.Ordinal)) return;
        try { System.Diagnostics.Process.Start(new System.Diagnostics.ProcessStartInfo(OperatingSystem.IsMacOS() ? "open" : "xdg-open", url) { UseShellExecute = false }); }
        catch (Exception e) when (e is System.ComponentModel.Win32Exception or InvalidOperationException) { }
    }

    internal async Task CheckAsync()
    {
        if (busy != null && !check.IsEnabled) return;
        busy?.Cancel(); busy = new CancellationTokenSource();
        check.IsEnabled = false; download.IsVisible = false; latest = null;
        SetStatus("Checking GitHub for the latest release…", false);
        try
        {
            using var client = UpdateChecker.CreateClient();
            var release = await UpdateChecker.CheckAsync(client, busy.Token);
            if (UpdateChecker.IsNewer(release.Version, CurrentVersion))
            {
                latest = release;
                download.Content = $"_Get Still {release.Version.ToString(3)}";
                download.IsVisible = true;
                string how = OperatingSystem.IsMacOS()
                    ? $" Download {(System.Runtime.InteropServices.RuntimeInformation.ProcessArchitecture == System.Runtime.InteropServices.Architecture.Arm64 ? UpdateChecker.MacArm64DmgName : UpdateChecker.MacX64DmgName)}, open it and drag Still to Applications to update."
                    : $" Download {UpdateChecker.LinuxArchiveName}, extract it and run ./install.sh to update.";
                SetStatus(UpdateChecker.Summary(release, CurrentVersion) + how, false);
            }
            else SetStatus(UpdateChecker.Summary(release, CurrentVersion), false);
        }
        catch (OperationCanceledException) when (busy.IsCancellationRequested) { }
        catch (Exception e) when (e is HttpRequestException or TaskCanceledException or FormatException or System.Text.Json.JsonException)
        {
            SetStatus("Couldn't reach GitHub. " + (e is HttpRequestException h && h.Message.StartsWith("GitHub") ? h.Message : "Check your connection and try again, or open Releases."), true);
        }
        finally { check.IsEnabled = true; }
    }

    private void SetStatus(string text, bool problem) { updateStatus.Text = text; updateStatus.Foreground = problem ? Ui.Warning : Ui.Ink; }

    /// <summary>A vector version of the app icon: clock hands in a plain ring on a flat tile.</summary>
    private static Viewbox ClockBadge(double size)
    {
        var canvas = new Canvas { Width = 64, Height = 64 };
        canvas.Children.Add(new Rectangle { Width = 64, Height = 64, RadiusX = 14, RadiusY = 14, Fill = Ui.Solid("#2A2A2A") });
        var ring = new Ellipse { Width = 42, Height = 42, Stroke = Ui.Solid("#F1F1F0"), StrokeThickness = 4 };
        Canvas.SetLeft(ring, 11); Canvas.SetTop(ring, 11); canvas.Children.Add(ring);
        canvas.Children.Add(Hand("M32 32V20", "#F1F1F0"));
        canvas.Children.Add(Hand("M32 32H41", "#E8A92C"));
        return new Viewbox { Child = canvas, Width = size, Height = size };
    }

    private static VectorPath Hand(string path, string color) =>
        new() { Data = Geometry.Parse(path), Stroke = Ui.Solid(color), StrokeThickness = 4, StrokeLineCap = PenLineCap.Round };
}
