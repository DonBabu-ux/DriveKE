using System.Collections;
using System.Collections.Generic;
using UnityEngine;
using UnityEngine.UI;
using TMPro;
using DRIVEKE.Core;
using DRIVEKE.Audio;
using DRIVEKE.Settings;

namespace DRIVEKE.UI
{
    /// <summary>
    /// Pause Menu overlay. Freezes gameplay, displays mission stats,
    /// and provides Resume/Restart/Settings/Main Menu actions.
    /// </summary>
    public sealed class PauseMenuController : MonoBehaviour
    {
        [Header("UI References")]
        public GameObject pausePanel;
        public TextMeshProUGUI pauseTitle;
        public TextMeshProUGUI missionNameText;
        public TextMeshProUGUI distanceText;
        public TextMeshProUGUI timeText;
        public TextMeshProUGUI collisionsText;
        public TextMeshProUGUI violationsText;

        [Header("Buttons")]
        public Button resumeButton;
        public Button restartButton;
        public Button settingsButton;
        public Button mainMenuButton;

        [Header("Settings Panel")]
        public GameObject settingsPanel;
        public Slider masterVolumeSlider;
        public Slider musicVolumeSlider;
        public Slider sfxVolumeSlider;
        public Toggle tiltSteeringToggle;
        public Toggle cameraShakeToggle;

        [Header("Confirmation Dialog")]
        public GameObject confirmDialog;
        public TextMeshProUGUI confirmMessage;
        public Button confirmYes;
        public Button confirmNo;

        [Header("Audio")]
        public AudioManager audioManager;
        public SettingsManager settings;

        private bool isPaused = false;
        private float previousTimeScale = 1f;
        private MissionManager missionManager;
        private GameManager gameManager;
        private SceneManagerController sceneController;

        private System.Action pendingConfirmAction;

        private void Awake()
        {
            // Start hidden
            if (pausePanel != null)
                pausePanel.SetActive(false);
            if (settingsPanel != null)
                settingsPanel.SetActive(false);
            if (confirmDialog != null)
                confirmDialog.SetActive(false);

            // Wire button clicks
            if (resumeButton != null)
                resumeButton.onClick.AddListener(OnResumeClicked);
            if (restartButton != null)
                restartButton.onClick.AddListener(OnRestartClicked);
            if (settingsButton != null)
                settingsButton.onClick.AddListener(OnSettingsClicked);
            if (mainMenuButton != null)
                mainMenuButton.onClick.AddListener(OnMainMenuClicked);

            if (confirmYes != null)
                confirmYes.onClick.AddListener(OnConfirmYes);
            if (confirmNo != null)
                confirmNo.onClick.AddListener(OnConfirmNo);

            // Wire settings sliders
            if (masterVolumeSlider != null)
                masterVolumeSlider.onValueChanged.AddListener(OnMasterVolumeChanged);
            if (musicVolumeSlider != null)
                musicVolumeSlider.onValueChanged.AddListener(OnMusicVolumeChanged);
            if (sfxVolumeSlider != null)
                sfxVolumeSlider.onValueChanged.AddListener(OnSfxVolumeChanged);
        }

        private void Start()
        {
            // Get references from ServiceLocator
            if (ServiceLocator.TryGet<GameManager>(out var gm))
                gameManager = gm;
            if (ServiceLocator.TryGet<SceneManagerController>(out var sc))
                sceneController = sc;
            if (ServiceLocator.TryGet<MissionManager>(out var mm))
                missionManager = mm;
            if (ServiceLocator.TryGet<AudioManager>(out var am))
                audioManager = am;
            if (ServiceLocator.TryGet<SettingsManager>(out var sm))
                settings = sm;

            // Initialize settings UI
            if (settings != null)
            {
                if (masterVolumeSlider != null)
                    masterVolumeSlider.value = settings.MasterVolume * 100f;
                if (musicVolumeSlider != null)
                    musicVolumeSlider.value = settings.MusicVolume * 100f;
                if (sfxVolumeSlider != null)
                    sfxVolumeSlider.value = settings.SfxVolume * 100f;
                if (tiltSteeringToggle != null)
                    tiltSteeringToggle.isOn = settings.TiltSteeringEnabled;
                if (cameraShakeToggle != null)
                    cameraShakeToggle.isOn = settings.CameraShakeEnabled;
            }
        }

        /// <summary>
        /// Toggle pause state. Can be called from gameplay (e.g., pause button).
        /// </summary>
        public void TogglePause()
        {
            if (isPaused)
                Resume();
            else
                Pause();
        }

        /// <summary>
        /// Pause the game.
        /// </summary>
        public void Pause()
        {
            if (isPaused) return;

            isPaused = true;
            previousTimeScale = Time.timeScale;
            Time.timeScale = 0f;

            // Show pause panel
            if (pausePanel != null)
                pausePanel.SetActive(true);

            // Update mission stats
            UpdateMissionStats();

            // Mute gameplay audio
            if (audioManager != null)
                audioManager.ApplyVolumes();

            // Play UI sound
            if (audioManager != null)
                audioManager.PlayNotice();

            GameEvents.RaiseSystemNotice("Game paused");
        }

        /// <summary>
        /// Resume the game.
        /// </summary>
        public void Resume()
        {
            if (!isPaused) return;

            isPaused = false;
            Time.timeScale = previousTimeScale;

            // Hide panels
            if (pausePanel != null)
                pausePanel.SetActive(false);
            if (settingsPanel != null)
                settingsPanel.SetActive(false);
            if (confirmDialog != null)
                confirmDialog.SetActive(false);

            // Play UI sound
            if (audioManager != null)
                audioManager.PlayConfirm();

            GameEvents.RaiseSystemNotice("Game resumed");
        }

        private void UpdateMissionStats()
        {
            if (missionManager == null) return;

            if (missionNameText != null)
                missionNameText.text = missionManager.CurrentMissionName ?? "Free Drive";
            if (distanceText != null)
                distanceText.text = $"Distance: {missionManager.DistanceTraveled:F1} km";
            if (timeText != null)
                timeText.text = $"Time: {missionManager.ElapsedTime:mm\\:ss}";
            if (collisionsText != null)
                collisionsText.text = $"Collisions: {missionManager.CollisionCount}";
            if (violationsText != null)
                violationsText.text = $"Violations: {missionManager.ViolationCount}";
        }

        private void OnResumeClicked()
        {
            if (audioManager != null)
                audioManager.PlayConfirm();
            Resume();
        }

        private void OnRestartClicked()
        {
            if (audioManager != null)
                audioManager.PlayNotice();

            // Show confirmation
            ShowConfirmDialog("Restart mission? Progress will be lost.", () =>
            {
                if (sceneController != null)
                {
                    StartCoroutine(sceneController.LoadSceneRoutine("03_CityGameplay", (success, msg) =>
                    {
                        if (!success)
                            Debug.LogError("Failed to restart mission: " + msg);
                    }));
                }
            });
        }

        private void OnSettingsClicked()
        {
            if (audioManager != null)
                audioManager.PlayNotice();

            if (settingsPanel != null)
                settingsPanel.SetActive(true);
        }

        private void OnMainMenuClicked()
        {
            if (audioManager != null)
                audioManager.PlayNotice();

            ShowConfirmDialog("Return to Main Menu? Mission progress will be lost.", () =>
            {
                if (sceneController != null)
                {
                    StartCoroutine(sceneController.LoadSceneRoutine("02_MainMenu", (success, msg) =>
                    {
                        if (!success)
                            Debug.LogError("Failed to load Main Menu: " + msg);
                    }));
                }
            });
        }

        private void ShowConfirmDialog(string message, System.Action onConfirm)
        {
            if (confirmDialog != null)
            {
                confirmDialog.SetActive(true);
                if (confirmMessage != null)
                    confirmMessage.text = message;
                pendingConfirmAction = onConfirm;
            }
        }

        private void OnConfirmYes()
        {
            if (audioManager != null)
                audioManager.PlayConfirm();

            if (confirmDialog != null)
                confirmDialog.SetActive(false);

            pendingConfirmAction?.Invoke();
            pendingConfirmAction = null;
        }

        private void OnConfirmNo()
        {
            if (audioManager != null)
                audioManager.PlayNotice();

            if (confirmDialog != null)
                confirmDialog.SetActive(false);

            pendingConfirmAction = null;
        }

        // Settings handlers
        private void OnMasterVolumeChanged(float value)
        {
            if (settings != null)
            {
                settings.SetVolume("master", value / 100f);
                if (audioManager != null)
                    audioManager.ApplyVolumes();
            }
        }

        private void OnMusicVolumeChanged(float value)
        {
            if (settings != null)
            {
                settings.SetVolume("music", value / 100f);
                if (audioManager != null)
                    audioManager.ApplyVolumes();
            }
        }

        private void OnSfxVolumeChanged(float value)
        {
            if (settings != null)
            {
                settings.SetVolume("sfx", value / 100f);
                if (audioManager != null)
                    audioManager.ApplyVolumes();
            }
        }

        private void Update()
        {
            // Handle back button (Android)
            if (Input.GetKeyDown(KeyCode.Escape))
            {
                TogglePause();
            }
        }

        private void OnDestroy()
        {
            // Ensure time scale is restored
            Time.timeScale = 1f;
        }
    }
}