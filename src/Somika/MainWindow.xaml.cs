using Somika.ViewModels;
using System.ComponentModel;
using System.Windows;

namespace Somika;

public partial class MainWindow : Window
{
    private readonly MainViewModel _viewModel;
    private bool _closingDone;

    public MainWindow()
    {
        InitializeComponent();
        _viewModel = new MainViewModel(Dispatcher);
        DataContext = _viewModel;
        Loaded += async (_, _) => await _viewModel.InitializeAsync();
    }

    protected override async void OnClosing(CancelEventArgs e)
    {
        base.OnClosing(e);
        if (_closingDone)
        {
            return;
        }

        // Kamera und Mikrofon sauber freigeben, dann erst schließen.
        e.Cancel = true;
        IsEnabled = false;
        await _viewModel.DisposeAsync();
        _closingDone = true;
        Close();
    }
}
