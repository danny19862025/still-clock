using System.Net.Http;
using System.Text.Json;
using System.Threading;
using System.Threading.Tasks;
using Avalonia.Automation;
using Avalonia.Input;
using Avalonia.Layout;

namespace Still.Linux;

public sealed partial class SettingsWindow
{
    private CancellationTokenSource? placeSearch;
    private TextBlock? weatherStatus;

    private void WeatherPage()
    {
        Section("Weather");
        Check("Show weather", P.ShowWeather, v => P.ShowWeather = v, rebuild: true);
        Note($"While this is on, Still gets a forecast from {Weather.Provider} every 15 minutes. It is free and needs no account. Only the location below is sent.");
        if (P.ShowWeather)
        {
            weatherStatus = Note(WeatherState.Status);
            var refresh = new Button { Content = "_Refresh now" };
            refresh.Click += async (_, _) => { if (app.Forecasts != null) await app.Forecasts.RefreshAsync(); };
            panel.Children.Add(refresh);
        }

        LocationSection();

        Section("Show");
        Check("Location name", P.WeatherShowPlace, v => P.WeatherShowPlace = v);
        Check("Sunrise and sunset", P.WeatherSun, v => P.WeatherSun = v);
        Check("Tonight’s conditions, low and wind", P.WeatherTonight, v => P.WeatherTonight = v);
        Choice("_Placement", Preferences.CalendarPlacements, P.WeatherPlacement, v => P.WeatherPlacement = v);
        Note($"Weather data by {Weather.Provider} (open-meteo.com), licensed CC BY 4.0.");
    }

    private void LocationSection()
    {
        Section("Location", P.WeatherPlace);
        var search = new TextBox { MaxLength = 60, Watermark = "City or town", VerticalContentAlignment = VerticalAlignment.Center };
        var go = new Button { Content = "S_earch", Margin = new Thickness(8, 0, 0, 0) };
        var row = new DockPanel();
        DockPanel.SetDock(go, Dock.Right); row.Children.Add(go); row.Children.Add(search);
        Row("Change _location", row, search);
        AutomationProperties.SetName(search, "Search for a city or town");
        var results = new StackPanel { Spacing = 6, Margin = new Thickness(0, 6, 0, 0) };
        var feedback = Copy("");
        AutomationProperties.SetLiveSetting(feedback, AutomationLiveSetting.Polite);
        panel.Children.Add(feedback); panel.Children.Add(results);

        async Task Find()
        {
            void Say(string text, bool problem = false) { feedback.Text = text; feedback.Foreground = problem ? Ui.Warning : Ui.Muted; }
            string query = (search.Text ?? "").Trim();
            results.Children.Clear();
            if (query.Length < 2) { Say("Type at least two letters of a city or town."); return; }
            placeSearch?.Cancel(); placeSearch = new CancellationTokenSource();
            var token = placeSearch.Token;
            Say("Searching…");
            try
            {
                using var client = Weather.CreateClient();
                var places = await Weather.SearchAsync(client, query, token);
                if (token.IsCancellationRequested) return;
                Say(places.Count == 0 ? $"No places found for “{query}”. Try a nearby larger town." : "Choose your location:");
                foreach (var place in places)
                {
                    var choose = new Button { Content = $"{place.Label} ({place.Latitude:0.##}, {place.Longitude:0.##})", HorizontalAlignment = HorizontalAlignment.Stretch, HorizontalContentAlignment = HorizontalAlignment.Left };
                    choose.Click += (_, _) =>
                    {
                        P.WeatherPlace = place.Label; P.WeatherLatitude = place.Latitude; P.WeatherLongitude = place.Longitude;
                        app.Apply(); ShowPage(page);
                    };
                    results.Children.Add(choose);
                }
            }
            catch (Exception e) when (e is HttpRequestException or TaskCanceledException or JsonException)
            {
                if (!token.IsCancellationRequested) Say("Couldn’t reach the place search. Check your connection and try again.", true);
            }
        }
        go.Click += async (_, _) => await Find();
        search.KeyDown += async (_, e) => { if (e.Key != Key.Enter) return; e.Handled = true; await Find(); };
    }
}
