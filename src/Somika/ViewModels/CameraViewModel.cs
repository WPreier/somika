using Somika.Infrastructure;
using System.Collections.ObjectModel;
using System.Runtime.InteropServices.WindowsRuntime;
using System.Windows;
using System.Windows.Input;
using System.Windows.Media;
using System.Windows.Media.Imaging;
using System.Windows.Threading;
using Windows.Devices.Enumeration;
using Windows.Graphics.Imaging;
using Windows.Media.Capture;
using Windows.Media.Capture.Frames;
using Windows.Media.Devices;
using Windows.Media.MediaProperties;

namespace Somika.ViewModels;

public sealed record CameraInfo(string Id, string Name);

/// <summary>Kameraauswahl, Live-Vorschau und Bildregler.</summary>
public sealed class CameraViewModel : ObservableObject, IAsyncDisposable
{
    private readonly Dispatcher _dispatcher;
    private readonly SemaphoreSlim _switchLock = new(1, 1);

    private MediaCapture? _capture;
    private MediaFrameReader? _reader;
    private WriteableBitmap? _preview;
    private byte[] _pixels = [];
    private int _frameBusy;
    private CameraInfo? _selectedCamera;
    private string _statusText = "";
    private bool _isPreviewOn = true;

    public CameraViewModel(Dispatcher dispatcher)
    {
        _dispatcher = dispatcher;
        OpenSettingsCommand = new RelayCommand(SystemDialogs.CameraSettings);
        OpenPrivacyCommand = new RelayCommand(SystemDialogs.CameraPrivacy);
    }

    public ObservableCollection<CameraInfo> Cameras { get; } = [];

    public ObservableCollection<CameraControlViewModel> Controls { get; } = [];

    public ICommand OpenSettingsCommand { get; }

    public ICommand OpenPrivacyCommand { get; }

    public ImageSource? Preview => _preview;

    public string StatusText
    {
        get => _statusText;
        private set => SetProperty(ref _statusText, value);
    }

    public CameraInfo? SelectedCamera
    {
        get => _selectedCamera;
        set
        {
            if (SetProperty(ref _selectedCamera, value))
            {
                _ = SwitchAsync();
            }
        }
    }

    /// <summary>Vorschau an/aus. Aus = Kamera wird freigegeben (Kamera-LED geht aus).</summary>
    public bool IsPreviewOn
    {
        get => _isPreviewOn;
        set
        {
            if (SetProperty(ref _isPreviewOn, value))
            {
                _ = SwitchAsync();
            }
        }
    }

    public async Task RefreshAsync()
    {
        DeviceInformationCollection found;
        try
        {
            found = await DeviceInformation.FindAllAsync(DeviceClass.VideoCapture);
        }
        catch (Exception ex)
        {
            StatusText = $"Kameras konnten nicht gelesen werden: {ex.Message}";
            return;
        }

        var previousId = _selectedCamera?.Id;
        Cameras.Clear();
        foreach (var d in found.Where(d => d.IsEnabled).OrderBy(d => d.Name))
        {
            Cameras.Add(new CameraInfo(d.Id, d.Name));
        }

        if (Cameras.Count == 0)
        {
            StatusText = "Keine Kamera gefunden.";
            SelectedCamera = null;
            return;
        }

        SelectedCamera = Cameras.FirstOrDefault(c => c.Id == previousId) ?? Cameras[0];
    }

    public async ValueTask DisposeAsync()
    {
        await _switchLock.WaitAsync();
        try
        {
            await StopAsync();
        }
        finally
        {
            _switchLock.Release();
        }
    }

    private async Task SwitchAsync()
    {
        await _switchLock.WaitAsync();
        try
        {
            await StopAsync();
            if (_selectedCamera is { } camera && IsPreviewOn)
            {
                await StartAsync(camera);
            }
            else if (_selectedCamera is not null)
            {
                StatusText = "Vorschau aus. Die Kamera ist freigegeben.";
            }
        }
        finally
        {
            _switchLock.Release();
        }
    }

    private async Task StartAsync(CameraInfo camera)
    {
        StatusText = "Kamera wird gestartet …";
        var readOnly = false;
        try
        {
            _capture = await InitializeAsync(camera.Id, MediaCaptureSharingMode.ExclusiveControl);
        }
        catch (UnauthorizedAccessException)
        {
            StatusText = "Kein Zugriff. Bitte unter Datenschutz › Kamera den Zugriff für Desktop-Apps erlauben.";
            return;
        }
        catch (Exception)
        {
            // Eine andere App nutzt die Kamera exklusiv: Vorschau ist trotzdem möglich, Regler nicht.
            try
            {
                _capture = await InitializeAsync(camera.Id, MediaCaptureSharingMode.SharedReadOnly);
                readOnly = true;
            }
            catch (Exception ex)
            {
                StatusText = $"Kamera kann nicht gestartet werden: {ex.Message}";
                return;
            }
        }

        LoadControls(_capture.VideoDeviceController, readOnly);

        var source = _capture.FrameSources.Values
            .Where(s => s.Info.SourceKind == MediaFrameSourceKind.Color)
            .OrderBy(s => s.Info.MediaStreamType == MediaStreamType.VideoPreview ? 0 : 1)
            .FirstOrDefault();
        if (source is null)
        {
            StatusText = "Die Kamera liefert kein Farbbild.";
            return;
        }

        _reader = await _capture.CreateFrameReaderAsync(source, MediaEncodingSubtypes.Bgra8);
        _reader.AcquisitionMode = MediaFrameReaderAcquisitionMode.Realtime;
        _reader.FrameArrived += OnFrameArrived;
        var status = await _reader.StartAsync();

        StatusText = status switch
        {
            MediaFrameReaderStartStatus.Success when readOnly =>
                "Die Kamera wird von einer anderen App verwendet: nur Vorschau, Regler gesperrt.",
            MediaFrameReaderStartStatus.Success => "",
            _ => $"Vorschau nicht möglich ({status}).",
        };
    }

    private static async Task<MediaCapture> InitializeAsync(string deviceId, MediaCaptureSharingMode mode)
    {
        var capture = new MediaCapture();
        try
        {
            await capture.InitializeAsync(new MediaCaptureInitializationSettings
            {
                VideoDeviceId = deviceId,
                StreamingCaptureMode = StreamingCaptureMode.Video,
                MemoryPreference = MediaCaptureMemoryPreference.Cpu,
                SharingMode = mode,
            });
            return capture;
        }
        catch
        {
            capture.Dispose();
            throw;
        }
    }

    private void LoadControls(VideoDeviceController c, bool readOnly)
    {
        Controls.Clear();
        (string Name, MediaDeviceControl Control)[] all =
        [
            ("Helligkeit", c.Brightness),
            ("Kontrast", c.Contrast),
            ("Farbton", c.Hue),
            ("Belichtung", c.Exposure),
            ("Weißabgleich", c.WhiteBalance),
            ("Fokus", c.Focus),
            ("Zoom", c.Zoom),
            ("Gegenlichtausgleich", c.BacklightCompensation),
        ];

        foreach (var (name, control) in all)
        {
            if (control.Capabilities.Supported && control.Capabilities.Max > control.Capabilities.Min)
            {
                Controls.Add(new CameraControlViewModel(name, control, readOnly));
            }
        }
    }

    private async Task StopAsync()
    {
        if (_reader is not null)
        {
            _reader.FrameArrived -= OnFrameArrived;
            try
            {
                await _reader.StopAsync();
            }
            catch (Exception)
            {
                // Kamera wurde bereits getrennt.
            }

            _reader.Dispose();
            _reader = null;
        }

        _capture?.Dispose();
        _capture = null;
        Controls.Clear();
        _preview = null;
        OnPropertyChanged(nameof(Preview));
    }

    // Läuft auf einem Hintergrund-Thread. Solange ein Bild noch angezeigt wird, werden neue verworfen.
    private void OnFrameArrived(MediaFrameReader sender, MediaFrameArrivedEventArgs args)
    {
        if (Interlocked.Exchange(ref _frameBusy, 1) == 1)
        {
            return;
        }

        var handedOff = false;
        try
        {
            using var frame = sender.TryAcquireLatestFrame();
            var bitmap = frame?.VideoMediaFrame?.SoftwareBitmap;
            if (bitmap is null)
            {
                return;
            }

            if (bitmap.BitmapPixelFormat != BitmapPixelFormat.Bgra8)
            {
                bitmap = SoftwareBitmap.Convert(bitmap, BitmapPixelFormat.Bgra8, BitmapAlphaMode.Ignore);
            }

            using (bitmap)
            {
                var width = bitmap.PixelWidth;
                var height = bitmap.PixelHeight;
                var size = width * height * 4;
                if (_pixels.Length != size)
                {
                    _pixels = new byte[size];
                }

                bitmap.CopyToBuffer(_pixels.AsBuffer());
                handedOff = true;
                _dispatcher.BeginInvoke(DispatcherPriority.Render, () => ShowFrame(width, height));
            }
        }
        catch (Exception)
        {
            // Einzelne fehlerhafte Bilder überspringen.
        }
        finally
        {
            if (!handedOff)
            {
                Volatile.Write(ref _frameBusy, 0);
            }
        }
    }

    private void ShowFrame(int width, int height)
    {
        try
        {
            if (_reader is null)
            {
                return; // Inzwischen gestoppt.
            }

            if (_preview is null || _preview.PixelWidth != width || _preview.PixelHeight != height)
            {
                _preview = new WriteableBitmap(width, height, 96, 96, PixelFormats.Bgr32, null);
                OnPropertyChanged(nameof(Preview));
            }

            _preview.WritePixels(new Int32Rect(0, 0, width, height), _pixels, width * 4, 0);
        }
        finally
        {
            Volatile.Write(ref _frameBusy, 0);
        }
    }
}
