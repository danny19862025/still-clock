using System.Globalization;
using System.Net.Http.Headers;
using System.Text.Json;

namespace Still.Core;

/// <summary>A forecast summary for the weather panel. Times are local to the forecast location.</summary>
public sealed record WeatherReport(
    double Temperature, int Code, bool IsDay, DateTime? Sunrise, DateTime? Sunset,
    int TonightCode, double? TonightLow, double? TonightWind, string TonightWindFrom,
    string Place, DateTime Fetched);

/// <summary>A place returned by the location search.</summary>
public sealed record WeatherPlace(string Name, string Region, string Country, double Latitude, double Longitude)
{
    public string Label => string.Join(", ", new[] { Name, Region, Country }.Where(s => !string.IsNullOrWhiteSpace(s)).Distinct());
}

/// <summary>Weather from Open-Meteo (free, no API key). Only used when the weather panel is turned on.</summary>
public static class Weather
{
    public const string Provider = "Open-Meteo";
    public const string ProviderUrl = "https://open-meteo.com";
    public static readonly TimeSpan RefreshEvery = TimeSpan.FromMinutes(15);

    private static readonly Dictionary<int, string> Conditions = new()
    {
        [0] = "Clear", [1] = "Mainly Clear", [2] = "Partly Cloudy", [3] = "Cloudy",
        [45] = "Fog", [48] = "Freezing Fog",
        [51] = "Light Drizzle", [53] = "Drizzle", [55] = "Heavy Drizzle", [56] = "Freezing Drizzle", [57] = "Freezing Drizzle",
        [61] = "Light Rain", [63] = "Rain", [65] = "Heavy Rain", [66] = "Freezing Rain", [67] = "Freezing Rain",
        [71] = "Light Snow", [73] = "Snow", [75] = "Heavy Snow", [77] = "Snow Grains",
        [80] = "Light Showers", [81] = "Showers", [82] = "Heavy Showers", [85] = "Snow Showers", [86] = "Heavy Snow Showers",
        [95] = "Thunderstorm", [96] = "Thunderstorm with Hail", [99] = "Thunderstorm with Hail",
    };
    private static readonly string[] Compass = ["N", "NNE", "NE", "ENE", "E", "ESE", "SE", "SSE", "S", "SSW", "SW", "WSW", "W", "WNW", "NW", "NNW"];

    /// <summary>Plain-language condition for a WMO weather code; code 0 reads "Sunny" by day.</summary>
    public static string Condition(int code, bool isDay) =>
        code == 0 && isDay ? "Sunny" : Conditions.TryGetValue(code, out var name) ? name : "Unknown";

    /// <summary>The line icon for a WMO weather code (file names shared by both apps).</summary>
    public static string Icon(int code, bool isDay)
    {
        string part = isDay ? "day" : "night";
        return code switch
        {
            <= 1 => "clear-" + part,
            2 => "partly-" + part,
            3 => "cloudy",
            45 or 48 => "fog",
            >= 51 and <= 57 => "drizzle",
            (>= 61 and <= 67) or (>= 80 and <= 82) => "rain",
            (>= 71 and <= 77) or 85 or 86 => "snow",
            >= 95 => "storm",
            _ => "cloudy",
        };
    }

    /// <summary>The first part of a place label: "Sydney, New South Wales, Australia" -> "Sydney".</summary>
    public static string ShortPlace(string? place) => (place ?? "").Split(',')[0].Trim();

    public static string CompassPoint(double degrees) => Compass[(int)Math.Round(((degrees % 360) + 360) % 360 / 22.5) % 16];

    public static string ForecastUrl(double latitude, double longitude) =>
        "https://api.open-meteo.com/v1/forecast?latitude=" + latitude.ToString("0.####", CultureInfo.InvariantCulture) +
        "&longitude=" + longitude.ToString("0.####", CultureInfo.InvariantCulture) +
        "&current=temperature_2m,weather_code,is_day&hourly=temperature_2m,weather_code,wind_speed_10m,wind_direction_10m" +
        "&daily=sunrise,sunset&timezone=auto&forecast_days=2&wind_speed_unit=kmh";

    public static string SearchUrl(string name) =>
        "https://geocoding-api.open-meteo.com/v1/search?count=6&language=en&format=json&name=" + Uri.EscapeDataString(name.Trim());

    /// <summary>
    /// Reads an Open-Meteo forecast. "Tonight" runs 6 pm to 6 am, or the rest of the night when it is already
    /// evening or early morning: its low, average wind, and most common condition (rain, snow or storms win if
    /// they last two hours or more).
    /// </summary>
    public static WeatherReport Parse(string json, string place, DateTime fetched)
    {
        using var doc = JsonDocument.Parse(json);
        var root = doc.RootElement;
        if (!root.TryGetProperty("current", out var current) || !root.TryGetProperty("hourly", out var hourly) || !root.TryGetProperty("daily", out var daily))
            throw new FormatException(root.TryGetProperty("reason", out var reason) ? reason.GetString() ?? "Unexpected weather data." : "Unexpected weather data.");

        double temperature = current.GetProperty("temperature_2m").GetDouble();
        int code = current.GetProperty("weather_code").GetInt32();
        bool isDay = current.GetProperty("is_day").GetInt32() == 1;
        int hour = DateTime.TryParse(current.GetProperty("time").GetString(), CultureInfo.InvariantCulture, DateTimeStyles.None, out var now) ? now.Hour : 12;

        DateTime? First(string key) =>
            daily.TryGetProperty(key, out var arr) && arr.GetArrayLength() > 0 &&
            DateTime.TryParse(arr[0].GetString(), CultureInfo.InvariantCulture, DateTimeStyles.None, out var t) ? t : null;

        // Hourly arrays start at 00:00 today, so hour h is index h.
        (int first, int last) = hour < 6 ? (hour, 6) : hour < 18 ? (18, 30) : (hour, 30);
        double[] temps = Numbers(hourly, "temperature_2m"), codes = Numbers(hourly, "weather_code");
        double[] speeds = Numbers(hourly, "wind_speed_10m"), dirs = Numbers(hourly, "wind_direction_10m");
        double? low = null; double speed = 0, wx = 0, wy = 0; int n = 0;
        var count = new Dictionary<int, int>();
        for (int i = first; i <= last && i < temps.Length; i++)
        {
            if (double.IsFinite(temps[i])) low = low is { } l ? Math.Min(l, temps[i]) : temps[i];
            if (i < codes.Length && double.IsFinite(codes[i])) { int c = (int)codes[i]; count[c] = count.GetValueOrDefault(c) + 1; }
            if (i < speeds.Length && i < dirs.Length && double.IsFinite(speeds[i]) && double.IsFinite(dirs[i]))
            {
                speed += speeds[i]; n++;
                wx += Math.Sin(dirs[i] * Math.PI / 180); wy += Math.Cos(dirs[i] * Math.PI / 180);
            }
        }
        int tonight = count.Count == 0 ? code : count.OrderByDescending(kv => kv.Value).ThenByDescending(kv => kv.Key).First().Key;
        var wet = count.Where(kv => kv.Key >= 51 && kv.Value >= 2).Select(kv => kv.Key).DefaultIfEmpty(-1).Max();
        if (wet >= 0) tonight = wet;
        string from = n > 0 ? CompassPoint(Math.Atan2(wx, wy) * 180 / Math.PI) : "";
        return new WeatherReport(temperature, code, isDay, First("sunrise"), First("sunset"), tonight, low, n > 0 ? speed / n : null, from, place, fetched);
    }

    private static double[] Numbers(JsonElement block, string key) =>
        block.TryGetProperty(key, out var arr) && arr.ValueKind == JsonValueKind.Array
            ? arr.EnumerateArray().Select(v => v.ValueKind == JsonValueKind.Number ? v.GetDouble() : double.NaN).ToArray()
            : [];

    public static IReadOnlyList<WeatherPlace> ParsePlaces(string json)
    {
        using var doc = JsonDocument.Parse(json);
        if (!doc.RootElement.TryGetProperty("results", out var results) || results.ValueKind != JsonValueKind.Array) return [];
        string S(JsonElement e, string k) => e.TryGetProperty(k, out var v) && v.ValueKind == JsonValueKind.String ? v.GetString() ?? "" : "";
        return results.EnumerateArray()
            .Where(r => r.TryGetProperty("latitude", out _) && r.TryGetProperty("longitude", out _))
            .Select(r => new WeatherPlace(S(r, "name"), S(r, "admin1"), S(r, "country"), r.GetProperty("latitude").GetDouble(), r.GetProperty("longitude").GetDouble()))
            .ToList();
    }

    public static HttpClient CreateClient()
    {
        var client = new HttpClient { Timeout = TimeSpan.FromSeconds(20) };
        // A generic product name; no account, machine or personal details are sent.
        client.DefaultRequestHeaders.UserAgent.Add(new ProductInfoHeaderValue("Still-Clock", "1.0"));
        return client;
    }

    public static async Task<WeatherReport> FetchAsync(HttpClient client, double latitude, double longitude, string place, CancellationToken cancel = default)
    {
        string json = await client.GetStringAsync(ForecastUrl(latitude, longitude), cancel);
        return Parse(json, place, DateTime.Now);
    }

    public static async Task<IReadOnlyList<WeatherPlace>> SearchAsync(HttpClient client, string name, CancellationToken cancel = default)
    {
        if (string.IsNullOrWhiteSpace(name) || name.Trim().Length < 2) return [];
        return ParsePlaces(await client.GetStringAsync(SearchUrl(name), cancel));
    }
}

/// <summary>The latest forecast shared by the clock, previews and Settings.</summary>
public static class WeatherState
{
    public static WeatherReport? Latest { get; private set; }
    /// <summary>A short status for Settings, e.g. "Updated 6:05 PM" or why the last attempt failed.</summary>
    public static string Status { get; private set; } = "Weather is off.";
    public static event Action? Changed;

    public static void Set(WeatherReport? report, string status) { Latest = report; Status = status; Changed?.Invoke(); }
    public static void SetStatus(string status) { Status = status; Changed?.Invoke(); }
}
