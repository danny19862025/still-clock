// Drives the real Linux app without a display, using a throwaway profile.
using System.Reflection;
using Avalonia;
using Avalonia.Controls;
using Avalonia.Controls.ApplicationLifetimes;
using Avalonia.Controls.Primitives;
using Avalonia.Headless;
using Avalonia.Interactivity;
using Avalonia.Threading;
using Avalonia.VisualTree;
using Still.Core;
using Still.Linux;

string root = Directory.CreateTempSubdirectory("still-ui-test-").FullName;
Environment.SetEnvironmentVariable("XDG_CONFIG_HOME", root);
Environment.SetEnvironmentVariable("XDG_CURRENT_DESKTOP", "");
typeof(Still.Linux.Program).GetField("socketPath", BindingFlags.NonPublic | BindingFlags.Static)!.SetValue(null, Path.Combine(root, "still.sock"));

int passed = 0, failed = 0;
void Test(string name, Action body)
{
    try { body(); passed++; Console.WriteLine("PASS " + name); }
    catch (Exception e) { failed++; Console.WriteLine($"FAIL {name}: {e}"); }
}
void True(bool value, string message) { if (!value) throw new Exception(message); }
void Pump() => Dispatcher.UIThread.RunJobs();
IEnumerable<T> All<T>(Window w) where T : Visual { Pump(); return w.GetVisualDescendants().OfType<T>().ToList(); }

void Run()
{
    var app = (ClockApplication)Application.Current!;
    app.OpenSettings(); Pump();
    var settings = (SettingsWindow)typeof(ClockApplication).GetField("settings", BindingFlags.NonPublic | BindingFlags.Instance)!.GetValue(app)!;
    ToggleSwitch Toggle(string name) => All<ToggleSwitch>(settings).Single(t => Avalonia.Automation.AutomationProperties.GetName(t) == name);

    Test("locking from the clock's menu updates open Settings", () =>
    {
        settings.Go("Advanced");
        True(Toggle("Lock position").IsChecked == false, "should start unlocked");
        var item = app.Clock.ContextMenu!.Items.OfType<MenuItem>().Single(i => (string)i.Header! == "_Lock position");
        item.RaiseEvent(new RoutedEventArgs(MenuItem.ClickEvent)); Pump();
        True(app.Preferences.Locked, "clock was not locked");
        True(Toggle("Lock position").IsChecked == true, "Settings still shows it unlocked");
        True(Toggle("Click through to the windows behind").IsEnabled, "click-through is still unavailable");
        app.Unlock();
    });

    Test("the Weather page follows the download status", () =>
    {
        // Preferences are set directly, so nothing is downloaded.
        app.Preferences.ShowWeather = true; settings.Go("Weather"); Pump();
        WeatherState.SetStatus("Updated 09:41 for Testville."); Pump();
        True(All<TextBlock>(settings).Any(t => t.Text == "Updated 09:41 for Testville." && t.IsEffectivelyVisible), "status text is stale");
        app.Preferences.ShowWeather = false;
    });

    foreach (string layout in Preferences.Layouts)
        Test($"every control works: {layout}", () =>
        {
            foreach (string page in new[] { "Style", "Effects", "Calendar", "Advanced" })
            {
                app.Preferences.Layout = layout; settings.Go(page);
                foreach (var t in All<ToggleSwitch>(settings))
                    for (int i = 0; i < 2; i++) { if (t.IsEnabled) t.IsChecked = !t.IsChecked; Pump(); }
                foreach (var s in All<Slider>(settings))
                    foreach (double v in new[] { s.Minimum, s.Maximum, (s.Minimum + s.Maximum) / 2 }) { s.Value = v; Pump(); }
                foreach (var c in All<ComboBox>(settings))
                {
                    if (Avalonia.Automation.AutomationProperties.GetName(c) == "Layout") continue;
                    int start = c.SelectedIndex;
                    for (int i = 0; i < Math.Min(c.ItemCount, 8); i++) { c.SelectedIndex = i; Pump(); }
                    c.SelectedIndex = start; Pump();
                }
            }
            True(double.IsFinite(app.Clock.Face.Width) && app.Clock.Face.Width > 0, "invalid clock size");
        });
}

// The app's own builder (so its bundled fonts are used), drawn by Skia into an off-screen window.
Still.Linux.Program.BuildAvaloniaApp().UseSkia().UseHeadless(new AvaloniaHeadlessPlatformOptions { UseHeadlessDrawing = false })
    .AfterSetup(_ => Dispatcher.UIThread.Post(() =>
    {
        try { Run(); } catch (Exception e) { failed++; Console.WriteLine("FAIL run: " + e); }
        ((IClassicDesktopStyleApplicationLifetime)Application.Current!.ApplicationLifetime!).Shutdown();
    }, DispatcherPriority.Background))
    .StartWithClassicDesktopLifetime([], ShutdownMode.OnExplicitShutdown);
Directory.Delete(root, true);
Console.WriteLine($"{passed} passed, {failed} failed.");
return failed == 0 ? 0 : 1;
