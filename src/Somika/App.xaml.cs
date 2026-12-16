using System.Windows;
using System.Windows.Threading;

namespace Somika;

public partial class App : Application
{
    private void OnUnhandledException(object sender, DispatcherUnhandledExceptionEventArgs e)
    {
        MessageBox.Show(e.Exception.Message, "Somika – unerwarteter Fehler",
            MessageBoxButton.OK, MessageBoxImage.Warning);
        e.Handled = true;
    }
}
