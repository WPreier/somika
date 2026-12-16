using NAudio.CoreAudioApi;
using Somika.Audio;
using Somika.Infrastructure;
using System.Collections.ObjectModel;
using System.Runtime.InteropServices;
using System.Windows.Input;
using System.Windows.Threading;

namespace Somika.ViewModels;

/// <summary>Ein Bereich der Oberfläche: entweder Wiedergabe (Lautsprecher) oder Aufnahme (Mikrofon).</summary>
public sealed class AudioSectionViewModel : ObservableObject, IDisposable
{
    private readonly AudioService _service;
    private readonly DataFlow _flow;
    private readonly Dispatcher _dispatcher;

    private MMDevice? _device;
    private WasapiCapture? _levelCapture;
    private AudioDeviceInfo? _selectedDevice;
    private bool _suppressDefaultChange;
    private double _volume;
    private bool _isMuted;
    private double _peak;
    private string _formatText = "";
    private string _errorText = "";
    private bool _isLevelTestActive;

    public AudioSectionViewModel(AudioService service, DataFlow flow, Dispatcher dispatcher)
    {
        _service = service;
        _flow = flow;
        _dispatcher = dispatcher;

        OpenSettingsCommand = new RelayCommand(flow == DataFlow.Render
            ? SystemDialogs.SoundSettings
            : SystemDialogs.MicrophonePrivacy);
        OpenClassicPanelCommand = new RelayCommand(() => SystemDialogs.ClassicSoundPanel(flow == DataFlow.Render ? 0 : 1));
        ToggleMuteCommand = new RelayCommand(() => IsMuted = !IsMuted, () => HasDevice);
    }

    public bool IsCapture => _flow == DataFlow.Capture;

    public string Title => IsCapture ? "Mikrofon" : "Lautsprecher / Kopfhörer";

    public string Glyph => IsCapture ? "\uE720" : "\uE767";

    public string SettingsButtonText => IsCapture ? "Mikrofon-Datenschutz" : "Windows-Soundeinstellungen";

    public ObservableCollection<AudioDeviceInfo> Devices { get; } = [];

    public ICommand OpenSettingsCommand { get; }

    public ICommand OpenClassicPanelCommand { get; }

    public ICommand ToggleMuteCommand { get; }

    public bool HasDevice => _device is not null;

    /// <summary>Auswahl = Standardgerät von Windows. Ein Wechsel hier setzt das Standardgerät.</summary>
    public AudioDeviceInfo? SelectedDevice
    {
        get => _selectedDevice;
        set
        {
            if (!SetProperty(ref _selectedDevice, value) || value is null)
            {
                return;
            }

            if (!_suppressDefaultChange)
            {
                Try(() => _service.SetDefaultDevice(value.Id), "Standardgerät konnte nicht gesetzt werden");
            }

            Attach(value.Id);
        }
    }

    /// <summary>Lautstärke in Prozent (0–100).</summary>
    public double Volume
    {
        get => _volume;
        set
        {
            value = Math.Clamp(Math.Round(value), 0, 100);
            if (SetProperty(ref _volume, value) && _device is not null)
            {
                Try(() => _device.AudioEndpointVolume.MasterVolumeLevelScalar = (float)(value / 100.0), "Lautstärke");
            }
        }
    }

    public bool IsMuted
    {
        get => _isMuted;
        set
        {
            if (SetProperty(ref _isMuted, value))
            {
                OnPropertyChanged(nameof(MuteGlyph));
                if (_device is not null)
                {
                    Try(() => _device.AudioEndpointVolume.Mute = value, "Stummschalten");
                }
            }
        }
    }

    public string MuteGlyph => (IsCapture, IsMuted) switch
    {
        (true, true) => "\uEC54",
        (true, false) => "\uE720",
        (false, true) => "\uE74F",
        _ => "\uE767",
    };

    /// <summary>Aktueller Pegel in Prozent (0–100).</summary>
    public double Peak
    {
        get => _peak;
        private set => SetProperty(ref _peak, value);
    }

    public string FormatText
    {
        get => _formatText;
        private set => SetProperty(ref _formatText, value);
    }

    public string ErrorText
    {
        get => _errorText;
        private set => SetProperty(ref _errorText, value);
    }

    /// <summary>
    /// Nur Mikrofon: Windows misst den Aufnahmepegel erst, wenn das Gerät aufnimmt.
    /// Der Test öffnet das Mikrofon (die Daten werden verworfen), damit der Pegel sichtbar wird.
    /// </summary>
    public bool IsLevelTestActive
    {
        get => _isLevelTestActive;
        set
        {
            if (SetProperty(ref _isLevelTestActive, value))
            {
                UpdateLevelCapture();
            }
        }
    }

    /// <summary>Liest die Geräteliste neu und wählt das aktuelle Standardgerät aus.</summary>
    public void Refresh()
    {
        ErrorText = "";
        IReadOnlyList<AudioDeviceInfo> devices;
        string? defaultId;
        try
        {
            devices = _service.GetDevices(_flow);
            defaultId = _service.GetDefaultDeviceId(_flow);
        }
        catch (COMException ex)
        {
            ErrorText = $"Geräte konnten nicht gelesen werden: {ex.Message}";
            return;
        }

        _suppressDefaultChange = true;
        try
        {
            Devices.Clear();
            foreach (var d in devices)
            {
                Devices.Add(d);
            }

            var selected = devices.FirstOrDefault(d => d.Id == defaultId) ?? devices.FirstOrDefault();
            if (selected is null)
            {
                _selectedDevice = null;
                OnPropertyChanged(nameof(SelectedDevice));
                Detach();
            }
            else if (selected.Id == _device?.ID)
            {
                // Gleiches Gerät: nur die Auswahl auf das neue Listenobjekt setzen.
                _selectedDevice = selected;
                OnPropertyChanged(nameof(SelectedDevice));
            }
            else
            {
                SelectedDevice = selected;
            }
        }
        finally
        {
            _suppressDefaultChange = false;
        }
    }

    /// <summary>Wird vom Haupt-Timer etwa 20-mal pro Sekunde aufgerufen.</summary>
    public void Tick()
    {
        if (_device is null)
        {
            Peak = 0;
            return;
        }

        try
        {
            Peak = Math.Round(_device.AudioMeterInformation.MasterPeakValue * 100, 1);
        }
        catch (COMException)
        {
            Peak = 0;
        }
    }

    public void Dispose() => Detach();

    private void Attach(string id)
    {
        Detach();
        try
        {
            _device = _service.GetDevice(id);
            var endpoint = _device.AudioEndpointVolume;
            _volume = Math.Round(endpoint.MasterVolumeLevelScalar * 100);
            _isMuted = endpoint.Mute;
            endpoint.OnVolumeNotification += OnVolumeNotification;
            FormatText = DescribeFormat(_device);
        }
        catch (COMException ex)
        {
            _device?.Dispose();
            _device = null;
            ErrorText = $"Gerät nicht verfügbar: {ex.Message}";
        }

        OnPropertyChanged(nameof(Volume));
        OnPropertyChanged(nameof(IsMuted));
        OnPropertyChanged(nameof(MuteGlyph));
        OnPropertyChanged(nameof(HasDevice));
        UpdateLevelCapture();
    }

    private void Detach()
    {
        StopLevelCapture();
        if (_device is null)
        {
            return;
        }

        try
        {
            _device.AudioEndpointVolume.OnVolumeNotification -= OnVolumeNotification;
        }
        catch (COMException)
        {
            // Gerät bereits entfernt.
        }

        _device.Dispose();
        _device = null;
        FormatText = "";
        OnPropertyChanged(nameof(HasDevice));
    }

    // Änderungen von außen (Tastatur-Lautstärketasten, Windows-Einstellungen, andere Apps).
    private void OnVolumeNotification(AudioVolumeNotificationData data)
    {
        _dispatcher.BeginInvoke(() =>
        {
            _volume = Math.Round(data.MasterVolume * 100);
            _isMuted = data.Muted;
            OnPropertyChanged(nameof(Volume));
            OnPropertyChanged(nameof(IsMuted));
            OnPropertyChanged(nameof(MuteGlyph));
        });
    }

    private void UpdateLevelCapture()
    {
        StopLevelCapture();
        if (!IsCapture || !IsLevelTestActive || _device is null)
        {
            return;
        }

        try
        {
            _levelCapture = new WasapiCapture(_device);
            _levelCapture.StartRecording();
        }
        catch (Exception ex) when (ex is COMException or UnauthorizedAccessException)
        {
            StopLevelCapture();
            ErrorText = "Mikrofon kann nicht geöffnet werden. Ist der Mikrofonzugriff für Desktop-Apps erlaubt?";
        }
    }

    private void StopLevelCapture()
    {
        if (_levelCapture is null)
        {
            return;
        }

        try
        {
            _levelCapture.StopRecording();
        }
        catch (COMException)
        {
            // Gerät bereits weg.
        }

        _levelCapture.Dispose();
        _levelCapture = null;
    }

    private static string DescribeFormat(MMDevice device)
    {
        try
        {
            var format = device.AudioClient.MixFormat;
            var channels = format.Channels switch
            {
                1 => "Mono",
                2 => "Stereo",
                var n => $"{n} Kanäle",
            };
            return $"{format.SampleRate / 1000.0:0.#} kHz · {channels}";
        }
        catch (COMException)
        {
            return "";
        }
    }

    private void Try(Action action, string what)
    {
        try
        {
            action();
            ErrorText = "";
        }
        catch (Exception ex) when (ex is COMException or InvalidCastException)
        {
            ErrorText = $"{what}: {ex.Message}";
        }
    }
}
