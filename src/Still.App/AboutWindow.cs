using System.Diagnostics;
using System.Windows.Automation;
using System.Windows.Input;
using VectorPath = System.Windows.Shapes.Path;

namespace Still.App;

/// <summary>About Still: the version, who made it, and links to the source, the issue tracker and Buy Me a Coffee.</summary>
/// <remarks>The Store edition has no update check: the Microsoft Store delivers updates.</remarks>
public sealed class AboutWindow : Window
{
    public static Version CurrentVersion => typeof(AboutWindow).Assembly.GetName().Version is { } v ? new Version(v.Major, v.Minor, Math.Max(0, v.Build)) : new Version(0, 0, 0);

    public AboutWindow()
    {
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
            Text = "A desktop clock for Windows, Linux and macOS. No account and no tracking. Still goes online only if you turn on weather (Open-Meteo). Updates come from the Microsoft Store.",
            TextWrapping = TextWrapping.Wrap, LineHeight = 21, Margin = new Thickness(0, 20, 0, 24)
        });
        var links = new WrapPanel();
        var source = LinkButton("Source code", Links.Repository);
        links.Children.Add(source);
        links.Children.Add(LinkButton("Report a problem", Links.Issues));
        links.Children.Add(LinkButton("Buy me a coffee", Links.Coffee));
        body.Children.Add(links);
        body.Children.Add(new TextBlock { Text = "MIT licence. Inspired by HTML Clock for Plasma by Marcin Orlowski.", Foreground = Ui.Muted, FontSize = 12, Margin = new Thickness(0, 16, 0, 0), TextWrapping = TextWrapping.Wrap });

        PreviewKeyDown += (_, e) => { if (e.Key == Key.Escape) { Close(); e.Handled = true; } };
        Loaded += (_, _) => source.Focus();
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
