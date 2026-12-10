using System.Runtime.InteropServices;
using System.Windows.Interop;
using System.Windows.Shell;

namespace Still.App;

/// <summary>
/// Frames the borderless Settings and About windows cleanly. A WPF window with WindowStyle=None and a
/// resizable border otherwise shows a thin white strip of the system frame along its top edge.
/// WindowChrome removes that strip while keeping resize edges, and DWM supplies Windows 11 rounded
/// corners and a border tinted to match the Dark/Light palette.
/// </summary>
internal static class WindowFrame
{
    [DllImport("dwmapi.dll")] private static extern int DwmSetWindowAttribute(IntPtr hwnd, int attribute, ref int value, int size);
    private const int DarkMode = 20, CornerPreference = 33, BorderColor = 34, Round = 2;

    public static void Apply(Window window, bool resizable)
    {
        WindowChrome.SetWindowChrome(window, new WindowChrome
        {
            CaptionHeight = 0,
            ResizeBorderThickness = resizable ? new Thickness(6) : new Thickness(0),
            GlassFrameThickness = new Thickness(0),
            CornerRadius = new CornerRadius(0),
            UseAeroCaptionButtons = false,
        });
        window.SourceInitialized += (_, _) => Style(window);
        // A maximized borderless window hangs over the screen edge by the resize border; pad it back in.
        window.StateChanged += (_, _) =>
        {
            if (window.Content is FrameworkElement content)
                content.Margin = window.WindowState == WindowState.Maximized ? new Thickness(7) : new Thickness(0);
        };
    }

    private static void Style(Window window)
    {
        var hwnd = new WindowInteropHelper(window).Handle;
        if (hwnd == IntPtr.Zero) return;
        // These attributes exist on Windows 11; on older systems the calls simply fail and change nothing.
        int round = Round, dark = Ui.Palette.IsLight ? 0 : 1;
        var c = Ui.C(Ui.Palette.Border);
        int border = c.R | (c.G << 8) | (c.B << 16);
        DwmSetWindowAttribute(hwnd, DarkMode, ref dark, sizeof(int));
        DwmSetWindowAttribute(hwnd, CornerPreference, ref round, sizeof(int));
        DwmSetWindowAttribute(hwnd, BorderColor, ref border, sizeof(int));
    }
}
