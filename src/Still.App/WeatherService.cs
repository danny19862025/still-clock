using System.Net.Http;
using System.Threading;
using System.Threading.Tasks;
using System.Windows.Threading;

namespace Still.App;

/// <summary>
/// Downloads the forecast while the weather panel is on: at once, then every 15 minutes
/// (every 2 minutes after a failure). Nothing is downloaded while it is off.
/// </summary>
internal sealed class WeatherService
{
    private readonly ClockApplication app;
    private readonly DispatcherTimer timer = new();
    private HttpClient? client;
    private CancellationTokenSource? busy;
    private string location = "";

    public WeatherService(ClockApplication application)
    {
        app = application;
        timer.Tick += async (_, _) => await RefreshAsync();
        WeatherState.Changed += () => app.Dispatcher.BeginInvoke(app.WeatherChanged);
    }

    /// <summary>Starts, stops or re-targets downloads to match the current preferences.</summary>
    public void Sync()
    {
        var p = app.Preferences;
        if (!p.ShowWeather)
        {
            if (location.Length == 0) return;
            location = ""; timer.Stop(); busy?.Cancel();
            WeatherState.Set(null, "Weather is off.");
            return;
        }
        string key = FormattableString.Invariant($"{p.WeatherLatitude:0.####},{p.WeatherLongitude:0.####}");
        if (key == location) return;
        location = key;
        WeatherState.Set(null, $"Loading weather for {p.WeatherPlace}…");
        _ = RefreshAsync();
    }

    public async Task RefreshAsync()
    {
        var p = app.Preferences;
        if (!p.ShowWeather) return;
        busy?.Cancel(); busy = new CancellationTokenSource();
        var token = busy.Token;
        timer.Stop();
        try
        {
            client ??= Weather.CreateClient();
            var report = await Weather.FetchAsync(client, p.WeatherLatitude, p.WeatherLongitude, p.WeatherPlace, token);
            if (token.IsCancellationRequested) return;
            WeatherState.Set(report, $"Updated {report.Fetched.ToString(p.Hour24 ? "HH:mm" : "h:mm tt")} for {p.WeatherPlace}.");
            timer.Interval = Weather.RefreshEvery;
        }
        catch (OperationCanceledException) when (token.IsCancellationRequested) { return; }
        catch (Exception e) when (e is HttpRequestException or TaskCanceledException or FormatException or System.Text.Json.JsonException or KeyNotFoundException or InvalidOperationException)
        {
            // Keep showing the last forecast, if any, and try again soon.
            WeatherState.SetStatus(WeatherState.Latest == null
                ? "Couldn't reach Open-Meteo. Trying again in 2 minutes."
                : "Couldn't refresh the weather; showing the last update. Trying again in 2 minutes.");
            timer.Interval = TimeSpan.FromMinutes(2);
        }
        if (app.Preferences.ShowWeather) timer.Start();
    }
}
