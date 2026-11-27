using System;
using System.Collections;
using System.Collections.Generic;
using System.Globalization;
using System.IO;
using DRIVEKE.Audio;
using DRIVEKE.Core;
using DRIVEKE.Optimization;
using DRIVEKE.Profile;
using DRIVEKE.Save;
using DRIVEKE.Settings;
using DRIVEKE.Vehicle;
using TMPro;
using UnityEngine;
using UnityEngine.Events;
using UnityEngine.EventSystems;
using UnityEngine.UI;

namespace DRIVEKE.UI
{
    /// <summary>
    /// Scene 01. Builds a real UI canvas, initializes every persistent service, and transitions only after live work completes.
    /// </summary>
    public sealed class BootScreenController : MonoBehaviour
    {
        private SaveSystem _saveSystem;
        private SaveResult _saveResult;
        private SaveData _data;
        private PlayerProfileManager _profile;
        private VehicleManager _vehicles;
        private SettingsManager _settings;
        private PerformanceManager _performance;
        private AudioManager _audio;
        private SceneManagerController _sceneController;

        private Canvas _canvas;
        private RectTransform _safeRoot;
        private TextMeshProUGUI _logo;
        private TextMeshProUGUI _subtitle;
        private TextMeshProUGUI _statusText;
        private TextMeshProUGUI _percentText;
        private TextMeshProUGUI _liveReadout;
        private TextMeshProUGUI _noticeText;
        private Image _progressFill;
        private Image _sweep;
        private Image _accent;
        private Button _retryButton;

        private UnityAction _retryAction;
        private float _targetProgress;
        private float _shownProgress;
        private float _elapsed;
        private bool _booting;

        private void Awake()
        {
            Application.targetFrameRate = 60;
            EnsureRuntimeRoots();
            BuildUi();
            StartCoroutine(RunBoot());
        }

        private void Update()
        {
            _elapsed += Time.unscaledDeltaTime;
            AnimateUi();
        }

        private void EnsureRuntimeRoots()
        {
            if (Camera.main == null)
            {
                GameObject cameraObject = new GameObject("Main Camera", typeof(Camera), typeof(AudioListener));
                cameraObject.tag = "MainCamera";
                Camera camera = cameraObject.GetComponent<Camera>();
                camera.clearFlags = CameraClearFlags.SolidColor;
                camera.backgroundColor = UiTheme.Charcoal;
                cameraObject.transform.position = new Vector3(0f, 0f, -10f);
            }
            else if (Camera.main.GetComponent<AudioListener>() == null)
            {
                Camera.main.gameObject.AddComponent<AudioListener>();
            }

            if (EventSystem.current == null)
            {
                new GameObject("EventSystem", typeof(EventSystem), typeof(StandaloneInputModule));
            }
        }

        private void BuildUi()
        {
            GameObject canvasObject = new GameObject("BootCanvas", typeof(Canvas), typeof(CanvasScaler), typeof(GraphicRaycaster));
            _canvas = canvasObject.GetComponent<Canvas>();
            _canvas.renderMode = RenderMode.ScreenSpaceOverlay;
            _canvas.sortingOrder = 100;

            CanvasScaler scaler = canvasObject.GetComponent<CanvasScaler>();
            scaler.uiScaleMode = CanvasScaler.ScaleMode.ScaleWithScreenSize;
            scaler.referenceResolution = new Vector2(1920f, 1080f);
            scaler.screenMatchMode = CanvasScaler.ScreenMatchMode.MatchWidthOrHeight;
            scaler.matchWidthOrHeight = 0.5f;

            _safeRoot = UiFactory.CreateRect("SafeArea", _canvas.transform, Vector2.zero, Vector2.one, Vector2.zero, Vector2.zero);
            _safeRoot.gameObject.AddComponent<SafeAreaFitter>();

            UiFactory.CreateImage("Backdrop", _safeRoot, UiTheme.Charcoal, Vector2.zero, Vector2.one, Vector2.zero, Vector2.zero);
            UiFactory.CreateImage("LeftShade", _safeRoot, UiTheme.WithAlpha(UiTheme.Panel, 0.55f),
                new Vector2(0f, 0f), new Vector2(0.08f, 1f), Vector2.zero, Vector2.zero);
            UiFactory.CreateImage("RightShade", _safeRoot, UiTheme.WithAlpha(UiTheme.Panel, 0.55f),
                new Vector2(0.92f, 0f), Vector2.one, Vector2.zero, Vector2.zero);

            _accent = UiFactory.CreateImage("AccentRule", _safeRoot, UiTheme.Blue,
                new Vector2(0.5f, 0.655f), new Vector2(0.5f, 0.655f), new Vector2(-420f, -1f), new Vector2(420f, 1f));

            _logo = UiFactory.CreateText("Logo", _safeRoot, "DRIVE KE", 86f, UiTheme.White, TextAlignmentOptions.Center,
                new Vector2(0.5f, 0.73f), new Vector2(0.5f, 0.73f), new Vector2(-600f, -70f), new Vector2(600f, 70f), FontStyles.Bold);
            _logo.characterSpacing = 6f;

            _subtitle = UiFactory.CreateText("Subtitle", _safeRoot, "THE EAST AFRICAN DRIVING EXPERIENCE", 24f, UiTheme.Muted, TextAlignmentOptions.Center,
                new Vector2(0.5f, 0.665f), new Vector2(0.5f, 0.665f), new Vector2(-600f, -30f), new Vector2(600f, 30f), FontStyles.Bold);
            _subtitle.characterSpacing = 3f;

            UiFactory.CreateImage("ProgressPanel", _safeRoot, UiTheme.WithAlpha(UiTheme.Panel, 0.96f),
                new Vector2(0.5f, 0.39f), new Vector2(0.5f, 0.39f), new Vector2(-560f, -110f), new Vector2(560f, 110f));

            UiFactory.CreateImage("PanelTopLine", _safeRoot, UiTheme.WithAlpha(UiTheme.Blue, 0.75f),
                new Vector2(0.5f, 0.39f), new Vector2(0.5f, 0.39f), new Vector2(-560f, 108f), new Vector2(560f, 110f));

            _statusText = UiFactory.CreateText("Status", _safeRoot, "Starting", 25f, UiTheme.White, TextAlignmentOptions.MidlineLeft,
                new Vector2(0.5f, 0.39f), new Vector2(0.5f, 0.39f), new Vector2(-500f, 42f), new Vector2(430f, 92f), FontStyles.Bold);

            _percentText = UiFactory.CreateText("Percent", _safeRoot, "0%", 25f, UiTheme.Orange, TextAlignmentOptions.MidlineRight,
                new Vector2(0.5f, 0.39f), new Vector2(0.5f, 0.39f), new Vector2(430f, 42f), new Vector2(500f, 92f), FontStyles.Bold);

            Image track = UiFactory.CreateImage("ProgressTrack", _safeRoot, UiTheme.WithAlpha(UiTheme.Muted, 0.28f),
                new Vector2(0.5f, 0.39f), new Vector2(0.5f, 0.39f), new Vector2(-500f, -6f), new Vector2(500f, 6f));

            _progressFill = UiFactory.CreateImage("ProgressFill", track.transform, UiTheme.Orange,
                new Vector2(0f, 0f), new Vector2(0f, 1f), new Vector2(3f, 3f), new Vector2(-3f, -3f));

            _sweep = UiFactory.CreateImage("ProgressSweep", track.transform, UiTheme.WithAlpha(UiTheme.White, 0.75f),
                new Vector2(0f, 0f), new Vector2(0f, 1f), new Vector2(0f, 3f), new Vector2(60f, -3f));

            _liveReadout = UiFactory.CreateText("LiveReadout", _safeRoot, "Preparing driver data", 20f, UiTheme.Muted, TextAlignmentOptions.BottomLeft,
                new Vector2(0f, 0f), new Vector2(0.7f, 0f), new Vector2(64f, 36f), new Vector2(-20f, 86f));

            _noticeText = UiFactory.CreateText("Notice", _safeRoot, string.Empty, 18f, UiTheme.Blue, TextAlignmentOptions.BottomRight,
                new Vector2(0.55f, 0f), Vector2.one, new Vector2(0f, 36f), new Vector2(-64f, 86f));

            _retryButton = UiFactory.CreateButton("RetryButton", _safeRoot, "RETRY", OnRetry,
                new Vector2(1f, 0f), new Vector2(1f, 0f), new Vector2(-260f, 104f), new Vector2(-64f, 152f));
            _retryButton.gameObject.SetActive(false);
        }

        private void AnimateUi()
        {
            float reveal = Mathf.SmoothStep(0f, 1f, Mathf.Clamp01(_elapsed / 0.65f));
            if (_logo != null)
            {
                Color color = UiTheme.White;
                color.a = reveal;
                _logo.color = color;
                _logo.rectTransform.localScale = Vector3.one * Mathf.Lerp(0.94f, 1f, reveal);
            }

            if (_subtitle != null)
            {
                Color color = UiTheme.Muted;
                color.a = reveal;
                _subtitle.color = color;
            }

            if (_accent != null)
            {
                _accent.rectTransform.localScale = new Vector3(reveal, 1f, 1f);
            }

            _shownProgress = Mathf.Lerp(_shownProgress, _targetProgress, 1f - Mathf.Exp(-7f * Time.unscaledDeltaTime));
            if (_progressFill != null)
            {
                _progressFill.rectTransform.anchorMax = new Vector2(Mathf.Clamp01(_shownProgress), 1f);
            }

            if (_sweep != null)
            {
                float centre = Mathf.Clamp01(_shownProgress);
                float pulse = (Mathf.Sin(_elapsed * 5f) * 0.5f + 0.5f) * 0.05f;
                _sweep.rectTransform.anchorMin = new Vector2(Mathf.Clamp01(centre - 0.045f + pulse * 0.2f), 0f);
                _sweep.rectTransform.anchorMax = new Vector2(Mathf.Clamp01(centre + 0.045f + pulse), 1f);
                Color sweepColor = UiTheme.WithAlpha(UiTheme.White, 0.2f + pulse * 6f);
                _sweep.color = sweepColor;
            }

            if (_percentText != null)
            {
                _percentText.text = Mathf.RoundToInt(_shownProgress * 100f).ToString(CultureInfo.InvariantCulture) + "%";
            }
        }

        private IEnumerator RunBoot()
        {
            if (_booting)
            {
                yield break;
            }

            _booting = true;
            ServiceLocator.Clear();
            GameManager.ResetForBoot();

            IReadOnlyList<BootStep> steps = BootSequenceDefinition.Steps;
            for (int i = 0; i < steps.Count - 1; i++)
            {
                BootStep step = steps[i];
                _statusText.text = step.Label;
                _targetProgress = (i + 1f) / steps.Count;
                GameEvents.RaiseBootProgress(step.Label, _targetProgress);

                bool success = ExecuteStep(step.Key);
                UpdateLiveReadout();
                SetNotice(StepDetail(step.Key, success), success);

                if (!success)
                {
                    ShowRetry("Boot failed at: " + step.Label, StartBootAgain);
                    yield break;
                }

                yield return new WaitForSecondsRealtime(0.22f);
            }

            yield return StartCoroutine(AttemptTransition());
        }

        private bool ExecuteStep(string key)
        {
            switch (key)
            {
                case "save_integrity":
                    _saveSystem = new SaveSystem(Path.Combine(Application.persistentDataPath, "DRIVEKE"));
                    _saveResult = _saveSystem.LoadOrCreate();
                    _data = _saveResult.Data;
                    ServiceLocator.Register(_saveSystem);
                    return _data != null;

                case "load_profile":
                    _profile = new PlayerProfileManager(_data);
                    ServiceLocator.Register(_profile);
                    return true;

                case "restore_settings":
                    _settings = new SettingsManager(_data.settings);
                    _performance = new PerformanceManager();
                    _performance.Apply(_data.settings);
                    ServiceLocator.Register(_settings);
                    ServiceLocator.Register(_performance);
                    return true;

                case "load_owned_vehicles":
                    _vehicles = new VehicleManager(_data, _profile);
                    _vehicles.EnsureStarterOwned();
                    ServiceLocator.Register(_vehicles);
                    return _vehicles.OwnedCount > 0 && _vehicles.GetSelectedSpec() != null;

                case "init_audio":
                    GameObject audioObject = new GameObject("AudioManager");
                    _audio = audioObject.AddComponent<AudioManager>();
                    _audio.Initialize(_settings);
                    ServiceLocator.Register(_audio);
                    _audio.PlayConfirm();
                    return _audio.IsInitialized;

                case "init_services":
                    GameObject sceneObject = new GameObject("SceneManagerController");
                    _sceneController = sceneObject.AddComponent<SceneManagerController>();
                    GameObject gameManagerObject = new GameObject("GameManager");
                    GameManager manager = gameManagerObject.AddComponent<GameManager>();
                    manager.Initialize(_data, _profile, _vehicles, _settings, _audio, _performance);
                    ServiceLocator.Register(_sceneController);
                    ServiceLocator.Register(manager);
                    return manager.IsReady;

                default:
                    return false;
            }
        }

        private IEnumerator AttemptTransition()
        {
            _statusText.text = "Opening main menu";
            _targetProgress = 1f;
            GameEvents.RaiseBootProgress("Opening main menu", 1f);

            if (_sceneController == null)
            {
                ShowRetry("Scene controller unavailable", StartBootAgain);
                yield break;
            }

            yield return StartCoroutine(_sceneController.LoadSceneRoutine(BootSequenceDefinition.TargetScene, (success, message) =>
            {
                if (!success)
                {
                    SetNotice(message, false);
                    ShowRetry("Main menu not installed — retry", StartBootAgain);
                }
                else
                {
                    SetNotice("Main menu loaded", true);
                }
            }));
        }

        private void StartBootAgain()
        {
            _retryButton.gameObject.SetActive(false);
            _booting = false;
            _targetProgress = 0f;
            _shownProgress = 0f;
            StartCoroutine(RunBoot());
        }

        private void OnRetry()
        {
            _audio?.PlayNotice();
            _retryAction?.Invoke();
        }

        private void ShowRetry(string message, UnityAction action)
        {
            _statusText.text = message;
            _retryAction = action;
            _retryButton.gameObject.SetActive(true);
        }

        private void SetNotice(string message, bool success)
        {
            if (_noticeText == null)
            {
                return;
            }

            _noticeText.text = message;
            _noticeText.color = success ? UiTheme.Blue : UiTheme.Danger;
        }

        private void UpdateLiveReadout()
        {
            if (_liveReadout == null)
            {
                return;
            }

            if (_profile == null || _vehicles == null)
            {
                _liveReadout.text = "Preparing driver data";
                return;
            }

            VehicleSpec spec = _vehicles.GetSelectedSpec();
            string vehicleName = spec != null ? spec.Name : "—";
            _liveReadout.text =
                _profile.Username + "  ·  " +
                PlayerProfileManager.RankName(_profile.Level) + "  ·  " +
                "KSh " + _profile.CashKSh.ToString("N0", CultureInfo.InvariantCulture) + "  ·  " +
                _vehicles.OwnedCount.ToString(CultureInfo.InvariantCulture) + " owned  ·  " +
                vehicleName;
        }

        private string StepDetail(string key, bool success)
        {
            if (!success)
            {
                return "Step failed: " + key;
            }

            switch (key)
            {
                case "save_integrity": return _saveResult != null ? _saveResult.Message : string.Empty;
                case "load_profile": return "Driver: " + _profile.Username + " / " + PlayerProfileManager.RankName(_profile.Level);
                case "restore_settings": return _performance.DescribeProfile(_settings.Data);
                case "load_owned_vehicles": return _vehicles.OwnedCount + " vehicle(s), selected " + _vehicles.GetSelectedSpec().Name;
                case "init_audio": return _audio.ChannelReport;
                case "init_services": return "GameManager ready";
                default: return string.Empty;
            }
        }
    }
}
