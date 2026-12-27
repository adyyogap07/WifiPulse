/// Mengirim notifikasi desktop Windows tanpa dependensi plugin eksternal.
/// Menggunakan BalloonTip (`System.Windows.Forms.NotifyIcon`) atau Toast fallback.
pub fn send_desktop_alert(title: &str, body: &str) {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        use std::process::Command;

        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let esc = |s: &str| s.replace('\'', "''").replace('\n', " ");
        let t = esc(title);
        let b = esc(body);

        let script = format!(
            "Add-Type -AssemblyName System.Windows.Forms; \
             $n = New-Object System.Windows.Forms.NotifyIcon; \
             $n.Icon = [System.Drawing.SystemIcons]::Warning; \
             $n.BalloonTipIcon = 'Warning'; \
             $n.BalloonTipTitle = '{t}'; \
             $n.BalloonTipText = '{b}'; \
             $n.Visible = $true; \
             $n.ShowBalloonTip(7000); \
             Start-Sleep -Seconds 2; \
             $n.Dispose();"
        );

        let _ = Command::new("powershell")
            .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &script])
            .creation_flags(CREATE_NO_WINDOW)
            .spawn();
    }

    #[cfg(not(target_os = "windows"))]
    {
        let _ = (title, body);
    }
}
