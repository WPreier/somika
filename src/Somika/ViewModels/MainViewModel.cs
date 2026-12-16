using NAudio.CoreAudioApi;
using Somika.Audio;
using Somika.Infrastructure;
using System.Windows.Input;
using System.Windows.Threading;

namespace Somika.ViewModels;

public sealed class MainViewModel : ObservableObject, IAsyncDisposable
{
    private readonly AudioService _audio = new();
    private readonly DispatcherTimer _meterTimer;
    private readonly DispatcherTimer _refreshDebounce;

    public MainViewModel(Dispatcher dispatcher)
    {
        Speakers = new AudioSectionViewModel(_audio, DataFlow.Render, dispatcher);
        Microphone = new AudioSectionViewModel(_audio, DataFlow.Capture, dispatcher);
        Camera = new CameraViewModel(dispatcher);

        RefreshCommand = new RelayCommand(() => _ = RefreshAllAsync());
        OpenClassicSoundCommand = new RelayCommand(() => SystemDialogs.ClassicSoundPanel());

        _meterTimer = new DispatcherTimer(TimeSpan.FromMilliseconds(50), DispatcherPriority.Background,
            (_, _) => { Speakers.Tick(); Microphone.Tick(); }, dispatcher);

        // Windows meldet Geräteänderungen oft mehrfach hintereinander: kurz sammeln, dann einmal neu laden.
        _refreshDebounce = new DispatcherTimer(TimeSpan.FromMilliseconds(300), DispatcherPriority.Normal,
            (_, _) => { _refreshDebounce!.Stop(); RefreshAudio(); }, dispatcher);
        _refreshDebounce.Stop();

        _audio.DevicesChanged += (_, _) => dispatcher.BeginInvoke(() =>
        {
            _refreshDebounce.Stop();
            _refreshDebounce.Start();
        });
    }

    public AudioSectionViewModel Speakers { get; }

    public AudioSectionViewModel Microphone { get; }

    public CameraViewModel Camera { get; }

    public ICommand RefreshCommand { get; }

    public ICommand OpenClassicSoundCommand { get; }

    public async Task InitializeAsync()
    {
        await RefreshAllAsync();
        _meterTimer.Start();
    }

    public async ValueTask DisposeAsync()
    {
        _meterTimer.Stop();
        _refreshDebounce.Stop();
        Speakers.Dispose();
        Microphone.Dispose();
        _audio.Dispose();
        await Camera.DisposeAsync();
    }

    private async Task RefreshAllAsync()
    {
        RefreshAudio();
        await Camera.RefreshAsync();
    }

    private void RefreshAudio()
    {
        Speakers.Refresh();
        Microphone.Refresh();
    }
}
