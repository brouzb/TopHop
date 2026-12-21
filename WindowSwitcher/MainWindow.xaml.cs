using System;
using System.Collections.ObjectModel;
using System.ComponentModel;
using System.Diagnostics;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.IO;
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;
using System.Text;
using System.Windows;
using System.Windows.Input;
using System.Windows.Interop;
using System.Windows.Media.Animation;
using System.Windows.Threading;
using Microsoft.Win32;
using Forms = System.Windows.Forms;

namespace WindowSwitcher
{
    public class WindowEntry : INotifyPropertyChanged
    {
        private string _title = string.Empty;

        public IntPtr Hwnd { get; set; }

        public string Title
        {
            get => _title;
            set
            {
                if (_title != value)
                {
                    _title = value;
                    OnPropertyChanged();
                }
            }
        }

        public event PropertyChangedEventHandler? PropertyChanged;

        private void OnPropertyChanged([CallerMemberName] string? name = null) =>
            PropertyChanged?.Invoke(this, new PropertyChangedEventArgs(name));
    }

    public partial class MainWindow : System.Windows.Window
    {
        public ObservableCollection<WindowEntry> Windows { get; set; } = new();

        private Forms.NotifyIcon? _notifyIcon;
        private Forms.ToolStripMenuItem? _startupMenuItem;
        private IntPtr _hookId = IntPtr.Zero;
        private LowLevelKeyboardProc? _proc;
        private OsdNotificationWindow? _osdWindow;

        private bool _comboActive = false;
        private bool _isExplicitExit = false;
        private bool _cleanedUp = false;

        private const string StartupRegKeyPath = @"Software\Microsoft\Windows\CurrentVersion\Run";
        private const string StartupValueName = "Window Switcher";

        private const int MaxCount = 5;
        private const int WH_KEYBOARD_LL = 13;
        private const int WM_KEYDOWN = 0x0100;
        private const int WM_KEYUP = 0x0101;
        private const int WM_SYSKEYDOWN = 0x0104;
        private const int WM_SYSKEYUP = 0x0105;

        private const int VK_SHIFT = 0x10;
        private const int VK_CONTROL = 0x11;
        private const int VK_MENU = 0x12;
        private const int VK_LSHIFT = 0xA0;
        private const int VK_RSHIFT = 0xA1;
        private const int VK_LCONTROL = 0xA2;
        private const int VK_RCONTROL = 0xA3;
        private const int VK_LMENU = 0xA4;
        private const int VK_RMENU = 0xA5;
        private const int VK_LWIN = 0x5B;
        private const int VK_RWIN = 0x5C;

        private const uint GA_ROOT = 2;
        private const int SW_SHOWMAXIMIZED = 3;
        private const int SW_RESTORE = 9;
        private const uint WPF_RESTORETOMAXIMIZED = 0x0002;

        public MainWindow()
        {
            InitializeComponent();
            ItemsListBox.ItemsSource = Windows;
            Windows.CollectionChanged += (_, _) =>
                EmptyNotice.Visibility = Windows.Count == 0 ? Visibility.Visible : Visibility.Collapsed;

            _osdWindow = new OsdNotificationWindow();
            SetupTray();

            _proc = HookCallback;
            _hookId = SetHook(_proc);
        }

        protected override void OnClosing(CancelEventArgs e)
        {
            if (!_isExplicitExit)
            {
                e.Cancel = true;
                Hide();
                return;
            }
            base.OnClosing(e);
        }

        private void Window_MouseLeftButtonDown(object sender, MouseButtonEventArgs e)
        {
            if (e.ChangedButton == MouseButton.Left && e.ButtonState == MouseButtonState.Pressed)
            {
                try { DragMove(); } catch { }
            }
        }

        private void MinimizeButton_Click(object sender, RoutedEventArgs e) => Hide();

        private void WindowItem_MouseLeftButtonDown(object sender, MouseButtonEventArgs e)
        {
            e.Handled = true;
            if (sender is FrameworkElement fe && fe.Tag is IntPtr hwnd)
            {
                if (!IsWindow(hwnd))
                {
                    RemoveByHwnd(hwnd, showOsd: false);
                    return;
                }

                for (int i = 0; i < Windows.Count; i++)
                {
                    if (Windows[i].Hwnd == hwnd)
                    {
                        Windows[i].Title = GetCleanShortTitle(hwnd);
                        ForceActivateWindow(hwnd);
                        _osdWindow?.ShowNotification($"{i + 1}/{Windows.Count}", Windows[i].Title, "#0A84FF", hwnd);
                        break;
                    }
                }
            }
        }

        private void SetupTray()
        {
            var contextMenu = new Forms.ContextMenuStrip();
            contextMenu.Items.Add("Show / Hide Panel", null, (_, _) => ToggleWindowVisibility());
            contextMenu.Items.Add("Clear All Windows", null, (_, _) => ResetListWithNotification("Clear"));
            contextMenu.Items.Add(new Forms.ToolStripSeparator());

            _startupMenuItem = new Forms.ToolStripMenuItem("Start with Windows")
            {
                CheckOnClick = true,
                Checked = IsStartupEnabled()
            };
            _startupMenuItem.Click += (_, _) =>
            {
                SetStartupEnabled(_startupMenuItem.Checked);
                _startupMenuItem.Checked = IsStartupEnabled();
            };
            contextMenu.Items.Add(_startupMenuItem);

            contextMenu.Items.Add(new Forms.ToolStripSeparator());
            contextMenu.Items.Add("Exit", null, (_, _) => ShutdownApp());

            contextMenu.Opening += (_, _) =>
            {
                if (_startupMenuItem != null)
                    _startupMenuItem.Checked = IsStartupEnabled();
            };

            _notifyIcon = new Forms.NotifyIcon
            {
                Icon = LoadAppIcon(),
                Visible = true,
                Text = "Window Switcher",
                ContextMenuStrip = contextMenu
            };

            _notifyIcon.MouseClick += (_, e) =>
            {
                if (e.Button == Forms.MouseButtons.Left)
                    ToggleWindowVisibility();
            };
        }

        private static bool IsStartupEnabled()
        {
            try
            {
                using var key = Registry.CurrentUser.OpenSubKey(StartupRegKeyPath, writable: false);
                var val = key?.GetValue(StartupValueName) as string;
                if (!string.IsNullOrWhiteSpace(val)) return true;
            }
            catch { }

            try
            {
                string legacyShortcut = Path.Combine(
                    Environment.GetFolderPath(Environment.SpecialFolder.Startup),
                    "Window Switcher.lnk");
                return File.Exists(legacyShortcut);
            }
            catch { return false; }
        }

        private static void SetStartupEnabled(bool enable)
        {
            try
            {
                string legacyShortcut = Path.Combine(
                    Environment.GetFolderPath(Environment.SpecialFolder.Startup),
                    "Window Switcher.lnk");
                if (File.Exists(legacyShortcut)) File.Delete(legacyShortcut);
            }
            catch { }

            try
            {
                using var key = Registry.CurrentUser.OpenSubKey(StartupRegKeyPath, writable: true)
                                ?? Registry.CurrentUser.CreateSubKey(StartupRegKeyPath);
                if (enable)
                {
                    string? exePath = Environment.ProcessPath;
                    if (!string.IsNullOrWhiteSpace(exePath))
                        key.SetValue(StartupValueName, $"\"{exePath}\" --silent");
                }
                else
                {
                    key.DeleteValue(StartupValueName, throwOnMissingValue: false);
                }
            }
            catch { }
        }

        private static System.Drawing.Icon LoadAppIcon()
        {
            try
            {
                string? exePath = Environment.ProcessPath;
                if (!string.IsNullOrWhiteSpace(exePath) && File.Exists(exePath))
                {
                    var extracted = System.Drawing.Icon.ExtractAssociatedIcon(exePath);
                    if (extracted != null) return extracted;
                }
            }
            catch { }

            return GenerateFallbackIcon();
        }

        private static System.Drawing.Icon GenerateFallbackIcon()
        {
            using var bitmap = new Bitmap(32, 32);
            using (var g = Graphics.FromImage(bitmap))
            {
                g.SmoothingMode = SmoothingMode.AntiAlias;

                using var backBrush = new SolidBrush(Color.FromArgb(160, 90, 90, 95));
                g.FillRoundedRectangle(backBrush, 2, 2, 19, 19, 4);

                using var frontBrush = new SolidBrush(Color.FromArgb(255, 10, 132, 255));
                g.FillRoundedRectangle(frontBrush, 10, 10, 19, 19, 4);

                using var borderPen = new Pen(Color.FromArgb(180, 255, 255, 255), 1.2f);
                g.DrawRoundedRectangle(borderPen, 10, 10, 19, 19, 4);
            }

            IntPtr hIcon = bitmap.GetHicon();
            try
            {
                using var temp = System.Drawing.Icon.FromHandle(hIcon);
                return (System.Drawing.Icon)temp.Clone();
            }
            finally
            {
                DestroyIcon(hIcon);
            }
        }

        public void ShowPanelFromExternal()
        {
            RefreshPinnedWindows();
            ShowAtBottomRight();
        }

        private void ToggleWindowVisibility()
        {
            if (IsVisible)
            {
                Hide();
            }
            else
            {
                RefreshPinnedWindows();
                ShowAtBottomRight();
            }
        }

        private void RefreshPinnedWindows()
        {
            for (int i = Windows.Count - 1; i >= 0; i--)
            {
                if (!IsWindow(Windows[i].Hwnd))
                    Windows.RemoveAt(i);
                else
                    Windows[i].Title = GetCleanShortTitle(Windows[i].Hwnd);
            }
        }

        private void ShowAtBottomRight()
        {
            if (double.IsNaN(Left) || Left <= 0)
            {
                var workingArea = SystemParameters.WorkArea;
                Left = workingArea.Right - Width - 10;
                Top = workingArea.Bottom - Height - 10;
            }
            Show();
            if (WindowState == WindowState.Minimized)
                WindowState = WindowState.Normal;
            Activate();
        }

        private IntPtr SetHook(LowLevelKeyboardProc proc)
        {
            using var curProcess = Process.GetCurrentProcess();
            using var curModule = curProcess.MainModule;
            return SetWindowsHookEx(WH_KEYBOARD_LL, proc, GetModuleHandle(curModule?.ModuleName), 0);
        }

        private delegate IntPtr LowLevelKeyboardProc(int nCode, IntPtr wParam, IntPtr lParam);

        private IntPtr HookCallback(int nCode, IntPtr wParam, IntPtr lParam)
        {
            if (nCode >= 0)
            {
                int vkCode = Marshal.ReadInt32(lParam);
                bool isKeyDown = (wParam == (IntPtr)WM_KEYDOWN || wParam == (IntPtr)WM_SYSKEYDOWN);
                bool isKeyUp = (wParam == (IntPtr)WM_KEYUP || wParam == (IntPtr)WM_SYSKEYUP);

                if (isKeyUp && (IsWinKey(vkCode) || IsCtrlKey(vkCode) || IsAltKey(vkCode) || IsShiftKey(vkCode)))
                {
                    _comboActive = false;
                }

                if (isKeyDown)
                {
                    bool winPressed = IsWinKey(vkCode) || IsAsyncDown(VK_LWIN) || IsAsyncDown(VK_RWIN);
                    bool ctrlPressed = IsCtrlKey(vkCode) || IsAsyncDown(VK_LCONTROL) || IsAsyncDown(VK_RCONTROL) || IsAsyncDown(VK_CONTROL);
                    bool altPressed = IsAltKey(vkCode) || IsAsyncDown(VK_LMENU) || IsAsyncDown(VK_RMENU) || IsAsyncDown(VK_MENU);
                    bool shiftPressed = IsShiftKey(vkCode) || IsAsyncDown(VK_LSHIFT) || IsAsyncDown(VK_RSHIFT) || IsAsyncDown(VK_SHIFT);

                    // بازیابی خودکار در صورت از دست رفتن WM_KEYUP (مثلاً پس از UAC یا قفل صفحه Win+L)
                    if (_comboActive && (!winPressed || (!ctrlPressed && !altPressed && !shiftPressed)))
                    {
                        _comboActive = false;
                    }

                    if (!_comboActive && winPressed && (IsWinKey(vkCode) || IsCtrlKey(vkCode) || IsAltKey(vkCode) || IsShiftKey(vkCode)))
                    {
                        if (ctrlPressed && !altPressed && !shiftPressed)
                        {
                            _comboActive = true;
                            SuppressStartMenu();
                            Dispatcher.BeginInvoke(ToggleActiveWindow);
                            return (IntPtr)1;
                        }
                        else if (altPressed && !ctrlPressed && !shiftPressed)
                        {
                            _comboActive = true;
                            SuppressStartMenu();
                            Dispatcher.BeginInvoke(CycleWindows);
                            return (IntPtr)1;
                        }
                        else if (shiftPressed && !ctrlPressed && !altPressed)
                        {
                            _comboActive = true;
                            SuppressStartMenu();
                            Dispatcher.BeginInvoke(() => ResetListWithNotification("Reset"));
                            return (IntPtr)1;
                        }
                    }
                }
            }
            return CallNextHookEx(_hookId, nCode, wParam, lParam);
        }

        private static void SuppressStartMenu()
        {
            keybd_event(0xFF, 0, 0, UIntPtr.Zero);
            keybd_event(0xFF, 0, 0x0002, UIntPtr.Zero);
        }

        private static bool IsWinKey(int vk) => vk == VK_LWIN || vk == VK_RWIN;
        private static bool IsCtrlKey(int vk) => vk == VK_LCONTROL || vk == VK_RCONTROL || vk == VK_CONTROL;
        private static bool IsAltKey(int vk) => vk == VK_LMENU || vk == VK_RMENU || vk == VK_MENU;
        private static bool IsShiftKey(int vk) => vk == VK_LSHIFT || vk == VK_RSHIFT || vk == VK_SHIFT;
        private static bool IsAsyncDown(int vk) => (GetAsyncKeyState(vk) & 0x8000) != 0;

        private IntPtr GetValidActiveWindow()
        {
            IntPtr fg = GetForegroundWindow();
            if (fg == IntPtr.Zero) return IntPtr.Zero;

            IntPtr root = GetAncestor(fg, GA_ROOT);
            if (root != IntPtr.Zero) fg = root;

            var myHandle = new WindowInteropHelper(this).Handle;
            var osdHandle = _osdWindow != null ? new WindowInteropHelper(_osdWindow).Handle : IntPtr.Zero;
            if ((myHandle != IntPtr.Zero && fg == myHandle) || (osdHandle != IntPtr.Zero && fg == osdHandle))
                return IntPtr.Zero;

            var className = new StringBuilder(128);
            GetClassName(fg, className, className.Capacity);
            string cls = className.ToString();
            if (cls is "Progman" or "WorkerW" or "Shell_TrayWnd" or "Shell_SecondaryTrayWnd")
                return IntPtr.Zero;

            return fg;
        }

        private static string GetCleanShortTitle(IntPtr hwnd)
        {
            var sb = new StringBuilder(256);
            GetWindowText(hwnd, sb, sb.Capacity);
            string raw = sb.ToString().Trim();

            if (string.IsNullOrWhiteSpace(raw))
                return "Window";

            if (raw.EndsWith(" - File Explorer", StringComparison.OrdinalIgnoreCase))
                raw = raw.Substring(0, raw.Length - " - File Explorer".Length).Trim();

            if (raw.Contains('\\') || raw.Contains('/'))
            {
                string trimmed = raw.TrimEnd('\\', '/');
                int lastSlash = Math.Max(trimmed.LastIndexOf('\\'), trimmed.LastIndexOf('/'));
                if (lastSlash >= 0 && lastSlash < trimmed.Length - 1)
                    raw = trimmed.Substring(lastSlash + 1);
            }
            else if (raw.Contains(" - "))
            {
                var parts = raw.Split(new[] { " - " }, StringSplitOptions.RemoveEmptyEntries);
                raw = parts[^1].Trim();
            }

            if (raw.Length > 24)
                raw = raw.Substring(0, 22) + "…";

            return raw;
        }

        private void ToggleActiveWindow()
        {
            IntPtr active = GetValidActiveWindow();
            if (active == IntPtr.Zero) return;

            string shortTitle = GetCleanShortTitle(active);

            for (int i = 0; i < Windows.Count; i++)
            {
                if (Windows[i].Hwnd == active)
                {
                    Windows.RemoveAt(i);
                    _osdWindow?.ShowNotification("Removed", $"{shortTitle} ({Windows.Count}/{MaxCount})", "#FF453A", active);
                    return;
                }
            }

            if (Windows.Count >= MaxCount)
            {
                _osdWindow?.ShowNotification("Full", $"Max {MaxCount} windows", "#FF9F0A", active);
                return;
            }

            Windows.Add(new WindowEntry { Hwnd = active, Title = shortTitle });
            _osdWindow?.ShowNotification("Pinned", $"{shortTitle} ({Windows.Count}/{MaxCount})", "#30D158", active);
        }

        private void CycleWindows()
        {
            for (int i = Windows.Count - 1; i >= 0; i--)
            {
                if (!IsWindow(Windows[i].Hwnd))
                    Windows.RemoveAt(i);
            }

            if (Windows.Count == 0)
            {
                _osdWindow?.ShowNotification("Empty", "No pinned windows", "#FF9F0A", GetForegroundWindow());
                return;
            }

            IntPtr current = GetValidActiveWindow();
            int index = -1;
            for (int i = 0; i < Windows.Count; i++)
            {
                if (Windows[i].Hwnd == current)
                {
                    index = i;
                    break;
                }
            }

            int nextIndex = (index + 1) % Windows.Count;
            var targetEntry = Windows[nextIndex];
            targetEntry.Title = GetCleanShortTitle(targetEntry.Hwnd);

            ForceActivateWindow(targetEntry.Hwnd);
            _osdWindow?.ShowNotification($"{nextIndex + 1}/{Windows.Count}", targetEntry.Title, "#0A84FF", targetEntry.Hwnd);
        }

        private void ForceActivateWindow(IntPtr target)
        {
            if (target == IntPtr.Zero || !IsWindow(target)) return;

            if (IsIconic(target))
            {
                var placement = new WINDOWPLACEMENT { length = Marshal.SizeOf<WINDOWPLACEMENT>() };
                if (GetWindowPlacement(target, ref placement) && (placement.flags & WPF_RESTORETOMAXIMIZED) != 0)
                    ShowWindow(target, SW_SHOWMAXIMIZED);
                else
                    ShowWindow(target, SW_RESTORE);
            }

            IntPtr foreWnd = GetForegroundWindow();
            if (foreWnd == target) return;

            uint foreThread = foreWnd != IntPtr.Zero ? GetWindowThreadProcessId(foreWnd, IntPtr.Zero) : 0;
            uint targetThread = GetWindowThreadProcessId(target, IntPtr.Zero);
            uint appThread = GetCurrentThreadId();

            bool attachedFore = false;
            bool attachedTarget = false;

            try
            {
                if (foreThread != 0 && foreThread != appThread)
                    attachedFore = AttachThreadInput(appThread, foreThread, true);

                if (targetThread != 0 && targetThread != appThread && targetThread != foreThread)
                    attachedTarget = AttachThreadInput(appThread, targetThread, true);

                BringWindowToTop(target);
                SetForegroundWindow(target);
            }
            finally
            {
                if (attachedTarget) AttachThreadInput(appThread, targetThread, false);
                if (attachedFore) AttachThreadInput(appThread, foreThread, false);
            }
        }

        private void ResetListWithNotification(string badge)
        {
            Windows.Clear();
            _osdWindow?.ShowNotification(badge, "All windows cleared", "#BF5AF2", GetForegroundWindow());
        }

        private void RemoveByHwnd(IntPtr hwnd, bool showOsd)
        {
            for (int i = 0; i < Windows.Count; i++)
            {
                if (Windows[i].Hwnd == hwnd)
                {
                    string removedTitle = Windows[i].Title;
                    Windows.RemoveAt(i);
                    if (showOsd)
                        _osdWindow?.ShowNotification("Removed", removedTitle, "#FF453A", hwnd);
                    break;
                }
            }
        }

        private void DeleteWindow_Click(object sender, RoutedEventArgs e)
        {
            e.Handled = true;
            if (sender is System.Windows.Controls.Button btn && btn.Tag is IntPtr hwnd)
                RemoveByHwnd(hwnd, showOsd: true);
        }

        private void ClearAll_Click(object sender, RoutedEventArgs e) => ResetListWithNotification("Clear");

        private void ShutdownApp()
        {
            _isExplicitExit = true;
            ForceCleanup();
            System.Windows.Application.Current.Shutdown();
        }

        public void ForceCleanup()
        {
            if (_cleanedUp) return;
            _cleanedUp = true;

            if (_hookId != IntPtr.Zero)
            {
                try { UnhookWindowsHookEx(_hookId); } catch { }
                _hookId = IntPtr.Zero;
            }

            if (_notifyIcon != null)
            {
                try
                {
                    _notifyIcon.Visible = false;
                    _notifyIcon.Dispose();
                }
                catch { }
                _notifyIcon = null;
            }

            if (_osdWindow != null)
            {
                try { _osdWindow.Close(); } catch { }
                _osdWindow = null;
            }
        }

        protected override void OnClosed(EventArgs e)
        {
            ForceCleanup();
            base.OnClosed(e);
        }

        #region Win32 API
        [StructLayout(LayoutKind.Sequential)]
        private struct Win32Point { public int X; public int Y; }

        [StructLayout(LayoutKind.Sequential)]
        private struct Win32Rect { public int Left; public int Top; public int Right; public int Bottom; }

        [StructLayout(LayoutKind.Sequential)]
        private struct WINDOWPLACEMENT
        {
            public int length;
            public uint flags;
            public uint showCmd;
            public Win32Point ptMinPosition;
            public Win32Point ptMaxPosition;
            public Win32Rect rcNormalPosition;
        }

        [DllImport("user32.dll")] private static extern IntPtr GetForegroundWindow();
        [DllImport("user32.dll")] private static extern IntPtr GetAncestor(IntPtr hwnd, uint gaFlags);
        [DllImport("user32.dll", CharSet = CharSet.Auto)] private static extern int GetWindowText(IntPtr hWnd, StringBuilder text, int count);
        [DllImport("user32.dll", CharSet = CharSet.Auto)] private static extern int GetClassName(IntPtr hWnd, StringBuilder lpClassName, int nMaxCount);
        [DllImport("user32.dll")] private static extern bool SetForegroundWindow(IntPtr hWnd);
        [DllImport("user32.dll")] private static extern bool BringWindowToTop(IntPtr hWnd);
        [DllImport("user32.dll")] private static extern bool IsWindow(IntPtr hWnd);
        [DllImport("user32.dll")] private static extern bool IsIconic(IntPtr hWnd);
        [DllImport("user32.dll")] private static extern bool ShowWindow(IntPtr hWnd, int nCmdShow);
        [DllImport("user32.dll", SetLastError = true)] [return: MarshalAs(UnmanagedType.Bool)] private static extern bool GetWindowPlacement(IntPtr hWnd, ref WINDOWPLACEMENT lpwndpl);
        [DllImport("user32.dll")] private static extern short GetAsyncKeyState(int vKey);
        [DllImport("user32.dll")] private static extern void keybd_event(byte bVk, byte bScan, uint dwFlags, UIntPtr dwExtraInfo);
        [DllImport("user32.dll")] private static extern uint GetWindowThreadProcessId(IntPtr hWnd, IntPtr lpdwProcessId);
        [DllImport("kernel32.dll")] private static extern uint GetCurrentThreadId();
        [DllImport("user32.dll")] private static extern bool AttachThreadInput(uint idAttach, uint idAttachTo, bool fAttach);
        [DllImport("user32.dll")] private static extern IntPtr SetWindowsHookEx(int idHook, LowLevelKeyboardProc lpfn, IntPtr hMod, uint dwThreadId);
        [DllImport("user32.dll")] private static extern bool UnhookWindowsHookEx(IntPtr hhk);
        [DllImport("user32.dll")] private static extern IntPtr CallNextHookEx(IntPtr hhk, int nCode, IntPtr wParam, IntPtr lParam);
        [DllImport("kernel32.dll")] private static extern IntPtr GetModuleHandle(string? lpModuleName);
        [DllImport("user32.dll", SetLastError = true)] private static extern bool DestroyIcon(IntPtr hIcon);
        #endregion
    }

    public class OsdNotificationWindow : System.Windows.Window
    {
        private readonly System.Windows.Controls.Border _badgeBorder;
        private readonly System.Windows.Controls.TextBlock _shortcutText;
        private readonly System.Windows.Controls.TextBlock _actionText;
        private readonly DispatcherTimer _hideTimer;

        private const int GWL_EXSTYLE = -20;
        private const int WS_EX_TRANSPARENT = 0x00000020;
        private const int WS_EX_TOOLWINDOW = 0x00000080;
        private const int WS_EX_NOACTIVATE = 0x08000000;

        [DllImport("user32.dll")] private static extern int GetWindowLong(IntPtr hwnd, int index);
        [DllImport("user32.dll")] private static extern int SetWindowLong(IntPtr hwnd, int index, int newStyle);
        [DllImport("user32.dll")] private static extern bool IsWindow(IntPtr hWnd);

        public OsdNotificationWindow()
        {
            WindowStyle = WindowStyle.None;
            AllowsTransparency = true;
            Background = System.Windows.Media.Brushes.Transparent;
            Topmost = true;
            ShowInTaskbar = false;
            ShowActivated = false;
            Focusable = false;
            IsHitTestVisible = false;
            SizeToContent = SizeToContent.WidthAndHeight;
            Opacity = 0;

            var outerBorder = new System.Windows.Controls.Border
            {
                CornerRadius = new CornerRadius(10),
                Background = new System.Windows.Media.SolidColorBrush(System.Windows.Media.Color.FromArgb(215, 22, 22, 26)),
                BorderBrush = new System.Windows.Media.SolidColorBrush(System.Windows.Media.Color.FromArgb(50, 255, 255, 255)),
                BorderThickness = new Thickness(1),
                Padding = new Thickness(10, 6, 12, 6),
                Margin = new Thickness(8),
                Effect = new System.Windows.Media.Effects.DropShadowEffect
                {
                    BlurRadius = 10,
                    ShadowDepth = 2,
                    Opacity = 0.35,
                    Color = System.Windows.Media.Colors.Black
                }
            };

            var stack = new System.Windows.Controls.StackPanel
            {
                Orientation = System.Windows.Controls.Orientation.Horizontal,
                VerticalAlignment = VerticalAlignment.Center
            };

            _badgeBorder = new System.Windows.Controls.Border
            {
                CornerRadius = new CornerRadius(5),
                Background = new System.Windows.Media.SolidColorBrush(System.Windows.Media.Color.FromRgb(10, 132, 255)),
                Padding = new Thickness(6, 2, 6, 2),
                Margin = new Thickness(0, 0, 8, 0),
                VerticalAlignment = VerticalAlignment.Center
            };

            _shortcutText = new System.Windows.Controls.TextBlock
            {
                Foreground = System.Windows.Media.Brushes.White,
                FontSize = 10.5,
                FontWeight = FontWeights.Bold,
                VerticalAlignment = VerticalAlignment.Center
            };
            _badgeBorder.Child = _shortcutText;

            _actionText = new System.Windows.Controls.TextBlock
            {
                Foreground = System.Windows.Media.Brushes.White,
                FontSize = 11.5,
                FontWeight = FontWeights.Medium,
                MaxWidth = 180,
                TextTrimming = TextTrimming.CharacterEllipsis,
                VerticalAlignment = VerticalAlignment.Center
            };

            stack.Children.Add(_badgeBorder);
            stack.Children.Add(_actionText);
            outerBorder.Child = stack;
            Content = outerBorder;

            _hideTimer = new DispatcherTimer { Interval = TimeSpan.FromMilliseconds(1650) };
            _hideTimer.Tick += (_, _) =>
            {
                _hideTimer.Stop();
                var fadeOut = new DoubleAnimation(0, TimeSpan.FromMilliseconds(250));
                fadeOut.Completed += (_, _) => Hide();
                BeginAnimation(OpacityProperty, fadeOut);
            };
        }

        protected override void OnSourceInitialized(EventArgs e)
        {
            base.OnSourceInitialized(e);
            var hwnd = new WindowInteropHelper(this).Handle;
            int exStyle = GetWindowLong(hwnd, GWL_EXSTYLE);
            SetWindowLong(hwnd, GWL_EXSTYLE, exStyle | WS_EX_TRANSPARENT | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE);
        }

        public void ShowNotification(string badge, string message, string hexBadgeColor, IntPtr targetHwnd = default)
        {
            _shortcutText.Text = badge;
            _actionText.Text = message;

            var color = (System.Windows.Media.Color)System.Windows.Media.ColorConverter.ConvertFromString(hexBadgeColor);
            _badgeBorder.Background = new System.Windows.Media.SolidColorBrush(color);

            if (!IsVisible) Show();
            UpdateLayout();

            Forms.Screen screen = (targetHwnd != IntPtr.Zero && IsWindow(targetHwnd))
                ? Forms.Screen.FromHandle(targetHwnd)
                : Forms.Screen.FromPoint(Forms.Cursor.Position);

            var area = screen.WorkingArea;
            double scaleX = 1.0, scaleY = 1.0;

            var source = PresentationSource.FromVisual(this);
            if (source?.CompositionTarget != null)
            {
                scaleX = source.CompositionTarget.TransformFromDevice.M11;
                scaleY = source.CompositionTarget.TransformFromDevice.M22;
            }

            double workLeft = area.Left * scaleX;
            double workTop = area.Top * scaleY;
            double workWidth = area.Width * scaleX;
            double workHeight = area.Height * scaleY;

            Left = workLeft + (workWidth - ActualWidth) / 2;
            Top = workTop + (workHeight - ActualHeight) / 2;

            _hideTimer.Stop();
            BeginAnimation(OpacityProperty, null);
            Opacity = 0.95;
            _hideTimer.Start();
        }
    }

    public static class GraphicsExtensions
    {
        public static void FillRoundedRectangle(this Graphics g, Brush brush, int x, int y, int width, int height, int radius)
        {
            using var path = new GraphicsPath();
            path.AddArc(x, y, radius, radius, 180, 90);
            path.AddArc(x + width - radius, y, radius, radius, 270, 90);
            path.AddArc(x + width - radius, y + height - radius, radius, radius, 0, 90);
            path.AddArc(x, y + height - radius, radius, radius, 90, 90);
            path.CloseFigure();
            g.FillPath(brush, path);
        }

        public static void DrawRoundedRectangle(this Graphics g, Pen pen, int x, int y, int width, int height, int radius)
        {
            using var path = new GraphicsPath();
            path.AddArc(x, y, radius, radius, 180, 90);
            path.AddArc(x + width - radius, y, radius, radius, 270, 90);
            path.AddArc(x + width - radius, y + height - radius, radius, radius, 0, 90);
            path.AddArc(x, y + height - radius, radius, radius, 90, 90);
            path.CloseFigure();
            g.DrawPath(pen, path);
        }
    }
}