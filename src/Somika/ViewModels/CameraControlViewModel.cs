using Somika.Infrastructure;
using System.Windows.Input;
using Windows.Media.Devices;

namespace Somika.ViewModels;

/// <summary>Ein Bildregler der Kamera (Helligkeit, Kontrast, Belichtung …), wie in den Windows-11-Kameraeinstellungen.</summary>
public sealed class CameraControlViewModel : ObservableObject
{
    private readonly MediaDeviceControl _control;
    private double _value;
    private bool _isAuto;

    public CameraControlViewModel(string name, MediaDeviceControl control, bool readOnly)
    {
        _control = control;
        Name = name;
        IsReadOnly = readOnly;

        var caps = control.Capabilities;
        Minimum = caps.Min;
        Maximum = caps.Max;
        Step = caps.Step > 0 ? caps.Step : 1;
        Default = caps.Default;
        AutoSupported = caps.AutoModeSupported;

        _value = control.TryGetValue(out var v) ? v : caps.Default;
        _isAuto = AutoSupported && control.TryGetAuto(out var auto) && auto;

        ResetCommand = new RelayCommand(Reset, () => !IsReadOnly);
    }

    public string Name { get; }

    public double Minimum { get; }

    public double Maximum { get; }

    public double Step { get; }

    public double Default { get; }

    public bool AutoSupported { get; }

    /// <summary>Kamera wird von einer anderen App exklusiv genutzt: Werte nur anzeigen.</summary>
    public bool IsReadOnly { get; }

    public bool CanEdit => !IsReadOnly;

    public ICommand ResetCommand { get; }

    public double Value
    {
        get => _value;
        set
        {
            value = Math.Clamp(Math.Round((value - Minimum) / Step) * Step + Minimum, Minimum, Maximum);
            if (!IsReadOnly && SetProperty(ref _value, value))
            {
                _control.TrySetValue(value);
            }
        }
    }

    public bool IsAuto
    {
        get => _isAuto;
        set
        {
            if (IsReadOnly || !AutoSupported || !SetProperty(ref _isAuto, value))
            {
                return;
            }

            _control.TrySetAuto(value);
            if (!value && _control.TryGetValue(out var v))
            {
                _value = v;
                OnPropertyChanged(nameof(Value));
            }

            OnPropertyChanged(nameof(IsSliderEnabled));
        }
    }

    public bool IsSliderEnabled => !IsReadOnly && !IsAuto;

    private void Reset()
    {
        if (AutoSupported)
        {
            IsAuto = false;
        }

        Value = Default;
    }
}
