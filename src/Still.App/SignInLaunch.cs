using System.Runtime.InteropServices;
using System.Threading.Tasks;
using Windows.ApplicationModel;

namespace Still.App;

/// <summary>
/// "Launch Still when I sign in" for the MSIX / Microsoft Store build, using the windows.startupTask
/// declared in packaging/AppxManifest.xml. Packaged apps can't use the HKCU Run key (their registry is
/// virtualised), and Windows lets the user or a policy override the choice, so every result says whether
/// Still may change it and, if not, why.
/// </summary>
internal static class SignInLaunch
{
    /// <summary>Must match the TaskId of the StartupTask in packaging/AppxManifest.xml.</summary>
    public const string TaskId = "StillStartup";

    public sealed record State(bool Enabled, bool CanChange, string? Notice);

    private static readonly State NotPackaged = new(false, false,
        "Launch at sign-in is available when Still is installed from the Microsoft Store.");

    /// <summary>True when Still runs with package identity (installed from MSIX or the Store).</summary>
    public static bool IsPackaged
    {
        get
        {
            try { return Package.Current?.Id != null; }
            catch (Exception e) when (e is InvalidOperationException or COMException) { return false; }
        }
    }

    public static async Task<State> GetAsync()
    {
        if (!IsPackaged) return NotPackaged;
        try { return Describe((await StartupTask.GetAsync(TaskId)).State); }
        catch (Exception e) when (e is COMException or ArgumentException or InvalidOperationException)
        { return new State(false, false, "Windows couldn't read the sign-in setting for Still."); }
    }

    public static async Task<State> SetAsync(bool enabled)
    {
        if (!IsPackaged) return NotPackaged;
        try
        {
            var task = await StartupTask.GetAsync(TaskId);
            if (enabled && task.State == StartupTaskState.Disabled) return Describe(await task.RequestEnableAsync());
            if (!enabled && task.State == StartupTaskState.Enabled) { task.Disable(); return Describe(task.State); }
            // Already as requested, or locked by the user or a policy: report why.
            return Describe(task.State);
        }
        catch (Exception e) when (e is COMException or ArgumentException or InvalidOperationException)
        { return new State(false, false, "Windows didn't allow the sign-in change. Your previous choice is still active."); }
    }

    private static State Describe(StartupTaskState state) => state switch
    {
        StartupTaskState.Enabled => new(true, true, null),
        StartupTaskState.Disabled => new(false, true, null),
        // Once the user turns it off in Windows, apps may not turn it back on themselves.
        StartupTaskState.DisabledByUser => new(false, false,
            "You turned Still off in Windows' startup apps. To start it at sign-in again, turn Still on in Settings > Apps > Startup."),
        StartupTaskState.DisabledByPolicy => new(false, false,
            "Your organisation's policy has turned off startup apps, so Still can't start at sign-in."),
        StartupTaskState.EnabledByPolicy => new(true, false,
            "Your organisation's policy starts Still at sign-in, so it can't be turned off here."),
        _ => new(false, false, "Windows reported an unknown sign-in setting for Still."),
    };
}
