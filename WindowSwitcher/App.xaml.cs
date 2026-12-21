using System;
using System.Linq;
using System.Threading;
using System.Windows;

namespace WindowSwitcher
{
    public partial class App : System.Windows.Application
    {
        private const string MutexName = "WindowSwitcher_SingleInstance_94F6C174";
        private const string ShowEventName = "WindowSwitcher_ShowPanel_94F6C174";

        private Mutex? _mutex;
        private EventWaitHandle? _showEvent;
        private RegisteredWaitHandle? _registeredWait;
        private MainWindow? _mainWindow;

        protected override void OnStartup(StartupEventArgs e)
        {
            base.OnStartup(e);

            _mutex = new Mutex(true, MutexName, out bool createdNew);
            if (!createdNew)
            {
                try
                {
                    using var existingEvent = EventWaitHandle.OpenExisting(ShowEventName);
                    existingEvent.Set();
                }
                catch { }

                Shutdown();
                return;
            }

            ShutdownMode = ShutdownMode.OnExplicitShutdown;

            DispatcherUnhandledException += (_, args) =>
            {
                _mainWindow?.ForceCleanup();
                args.Handled = false;
            };

            AppDomain.CurrentDomain.UnhandledException += (_, _) =>
            {
                _mainWindow?.ForceCleanup();
            };

            _showEvent = new EventWaitHandle(false, EventResetMode.AutoReset, ShowEventName);

            _mainWindow = new MainWindow();
            MainWindow = _mainWindow;

            _registeredWait = ThreadPool.RegisterWaitForSingleObject(
                _showEvent,
                (_, _) => _mainWindow.Dispatcher.BeginInvoke(() => _mainWindow.ShowPanelFromExternal()),
                null,
                Timeout.Infinite,
                false);

            bool startSilent = e.Args.Any(a => a.Equals("--silent", StringComparison.OrdinalIgnoreCase));
            if (!startSilent)
            {
                _mainWindow.ShowPanelFromExternal();
            }
        }

        protected override void OnExit(ExitEventArgs e)
        {
            _mainWindow?.ForceCleanup();

            try { _registeredWait?.Unregister(null); } catch { }
            try { _showEvent?.Dispose(); } catch { }
            try { _mutex?.ReleaseMutex(); } catch { }
            try { _mutex?.Dispose(); } catch { }

            base.OnExit(e);
        }
    }
}