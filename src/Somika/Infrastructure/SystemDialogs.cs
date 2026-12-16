using System.Diagnostics;

namespace Somika.Infrastructure;

/// <summary>Öffnet die passenden Seiten der Windows-Einstellungen und der Systemsteuerung.</summary>
public static class SystemDialogs
{
    public static void SoundSettings() => OpenUri("ms-settings:sound");

    public static void CameraSettings() => OpenUri("ms-settings:camera");

    public static void MicrophonePrivacy() => OpenUri("ms-settings:privacy-microphone");

    public static void CameraPrivacy() => OpenUri("ms-settings:privacy-webcam");

    /// <summary>Klassischer Dialog "Sound" (mmsys.cpl). Tab 0 = Wiedergabe, 1 = Aufnahme.</summary>
    public static void ClassicSoundPanel(int tab = 0) =>
        Start("control.exe", $"mmsys.cpl,,{tab}");

    private static void OpenUri(string uri) =>
        Process.Start(new ProcessStartInfo(uri) { UseShellExecute = true });

    private static void Start(string file, string args) =>
        Process.Start(new ProcessStartInfo(file, args) { UseShellExecute = true });
}
