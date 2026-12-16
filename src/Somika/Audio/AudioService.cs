using NAudio.CoreAudioApi;
using NAudio.CoreAudioApi.Interfaces;
using System.Runtime.InteropServices;

namespace Somika.Audio;

public sealed record AudioDeviceInfo(string Id, string Name);

/// <summary>
/// Zugriff auf die Windows-Audioendpunkte (Core Audio / WASAPI) und Meldungen bei
/// Geräteänderungen. Die Ereignisse kommen auf einem Hintergrund-Thread.
/// </summary>
public sealed class AudioService : IMMNotificationClient, IDisposable
{
    private readonly MMDeviceEnumerator _enumerator = new();

    public AudioService() => _enumerator.RegisterEndpointNotificationCallback(this);

    /// <summary>Ein Gerät kam hinzu, ging weg oder das Standardgerät hat gewechselt.</summary>
    public event EventHandler? DevicesChanged;

    public IReadOnlyList<AudioDeviceInfo> GetDevices(DataFlow flow)
    {
        var result = new List<AudioDeviceInfo>();
        foreach (var device in _enumerator.EnumerateAudioEndPoints(flow, DeviceState.Active))
        {
            using (device)
            {
                try
                {
                    result.Add(new AudioDeviceInfo(device.ID, device.FriendlyName));
                }
                catch (COMException)
                {
                    // Gerät verschwand während der Abfrage.
                }
            }
        }

        return result.OrderBy(d => d.Name, StringComparer.CurrentCultureIgnoreCase).ToList();
    }

    public string? GetDefaultDeviceId(DataFlow flow)
    {
        if (!_enumerator.HasDefaultAudioEndpoint(flow, Role.Multimedia))
        {
            return null;
        }

        using var device = _enumerator.GetDefaultAudioEndpoint(flow, Role.Multimedia);
        return device.ID;
    }

    public MMDevice GetDevice(string id) => _enumerator.GetDevice(id);

    public void SetDefaultDevice(string id) => PolicyConfig.SetDefaultEndpoint(id);

    public void Dispose()
    {
        _enumerator.UnregisterEndpointNotificationCallback(this);
        _enumerator.Dispose();
    }

    void IMMNotificationClient.OnDeviceStateChanged(string deviceId, DeviceState newState) => Raise();

    void IMMNotificationClient.OnDeviceAdded(string pwstrDeviceId) => Raise();

    void IMMNotificationClient.OnDeviceRemoved(string deviceId) => Raise();

    void IMMNotificationClient.OnDefaultDeviceChanged(DataFlow flow, Role role, string defaultDeviceId)
    {
        if (role == Role.Multimedia)
        {
            Raise();
        }
    }

    void IMMNotificationClient.OnPropertyValueChanged(string pwstrDeviceId, PropertyKey key)
    {
        // Kommt sehr häufig (z. B. bei jeder Pegeländerung mancher Treiber) und wird ignoriert.
    }

    private void Raise() => DevicesChanged?.Invoke(this, EventArgs.Empty);
}
