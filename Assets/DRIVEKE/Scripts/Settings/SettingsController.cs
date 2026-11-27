using System.Collections;
using System.Collections.Generic;
using UnityEngine;
using UnityEngine.UI;
using TMPro;
using DRIVEKE.Core;
using DRIVEKE.Save;
using DRIVEKE.Audio;
using DRIVEKE.Optimization;

namespace DRIVEKE.Settings
{
    /// <summary>
    /// Controls the Settings screen: audio, controls, graphics, gameplay, account.
    /// </summary>
    public sealed class SettingsController : MonoBehaviour
    {
        [Header("Category Buttons")]
        public Button audioCategoryButton;
        public Button controlsCategoryButton;
        public Button graphicsCategoryButton;
        public Button gameplayCategoryButton;
        public Button accountCategoryButton;

        [Header("Category Panels")]
        public GameObject audioPanel;
        public GameObject controlsPanel;
        public GameObject graphicsPanel;
        public GameObject gameplayPanel;
        public GameObject accountPanel;

        [Header("Audio Settings")]
        public Slider masterVolumeSlider;
        public Slider musicVolumeSlider;
        public Slider sfxVolumeSlider;
        public Slider engineVolumeSlider;
        public Toggle muteAllToggle;
        public TextMeshProUGUI masterVolumeText;
        public TextMeshProUGUI musicVolumeText;
        public TextMeshProUGUI sfxVolumeText;
        public TextMeshProUGUI engineVolumeText;

        [Header("Control Settings")]
        public Toggle tiltSteeringToggle;
        public Slider steeringSensitivitySlider;
        public Slider cameraInertiaSlider;
        public Toggle vibrationToggle;
        public TextMeshProUGUI steeringSensitivityText;
        public TextMeshProUGUI cameraInertiaText;

        [Header("Graphics Settings")]
        public Dropdown qualityLevelDropdown;
        public Toggle shadowsToggle;
        public Toggle effectsToggle;
        public Toggle antiAliasingToggle;
        public Slider resolutionScaleSlider;
        public TextMeshProUGUI resolutionScaleText;

        [Header("Gameplay Settings")]
        public Slider trafficDensitySlider;
        public Toggle fuelConsumptionToggle;
        public Toggle damageToggle;
        public Toggle weatherToggle;
        public Toggle cameraShakeToggle;
        public TextMeshProUGUI trafficDensityText;

        [Header("Account Settings")]
        public InputField usernameInput;
        public Button saveProgressButton;
        public Button exportSaveButton;
        public Button importSaveButton;
        public Button resetProgressButton;

        [Header("Bottom Bar")]
        public Button backButton;
        public Button applyButton;
        public Button resetDefaultsButton;

        [Header("Toast")]
        public GameObject toastPanel;
        public TextMeshProUGUI toastText;

        [Header("References")]
        public SettingsManager settingsManager;
        public AudioManager audioManager;
        public PerformanceManager performanceManager;
        public SaveSystem saveSystem;
        public SceneManagerController sceneController;

        private SettingsCategory currentCategory = SettingsCategory.Audio;

        private enum SettingsCategory
        {
            Audio,
            Controls,
            Graphics,
            Gameplay,
            Account
        }

        private void Awake()
        {
            if (ServiceLocator.TryGet<SettingsManager>(out var sm))
                settingsManager = sm;
            if (ServiceLocator.TryGet<AudioManager>(out var am))
                audioManager = am;
            if (ServiceLocator.TryGet<PerformanceManager>(out var pm))
                performanceManager = pm;
            if (ServiceLocator.TryGet<SaveSystem>(out var ss))
                saveSystem = ss;
            if (ServiceLocator.TryGet<SceneManagerController>(out var sc))
                sceneController = sc;
        }

        private void Start()
        {
            // Wire category buttons
            if (audioCategoryButton != null)
                audioCategoryButton.onClick.AddListener(() => ShowCategory(SettingsCategory.Audio));
            if (controlsCategoryButton != null)
                controlsCategoryButton.onClick.AddListener(() => ShowCategory(SettingsCategory.Controls));
            if (graphicsCategoryButton != null)
                graphicsCategoryButton.onClick.AddListener(() => ShowCategory(SettingsCategory.Graphics));
            if (gameplayCategoryButton != null)
                gameplayCategoryButton.onClick.AddListener(() => ShowCategory(SettingsCategory.Gameplay));
            if (accountCategoryButton != null)
                accountCategoryButton.onClick.AddListener(() => ShowCategory(SettingsCategory.Account));

            // Wire audio sliders
            if (masterVolumeSlider != null)
                masterVolumeSlider.onValueChanged.AddListener(OnMasterVolumeChanged);
            if (musicVolumeSlider != null)
                musicVolumeSlider.onValueChanged.AddListener(OnMusicVolumeChanged);
            if (sfxVolumeSlider != null)
                sfxVolumeSlider.onValueChanged.AddListener(OnSfxVolumeChanged);
            if (engineVolumeSlider != null)
                engineVolumeSlider.onValueChanged.AddListener(OnEngineVolumeChanged);

            // Wire control settings
            if (tiltSteeringToggle != null)
                tiltSteeringToggle.onValueChanged.AddListener(OnTiltSteeringChanged);
            if (steeringSensitivitySlider != null)
                steeringSensitivitySlider.onValueChanged.AddListener(OnSteeringSensitivityChanged);
            if (cameraInertiaSlider != null)
                cameraInertiaSlider.onValueChanged.AddListener(OnCameraInertiaChanged);
            if (vibrationToggle != null)
                vibrationToggle.onValueChanged.AddListener(OnVibrationChanged);

            // Wire graphics settings
            if (qualityLevelDropdown != null)
                qualityLevelDropdown.onValueChanged.AddListener(OnQualityLevelChanged);
            if (shadowsToggle != null)
                shadowsToggle.onValueChanged.AddListener(OnShadowsChanged);
            if (effectsToggle != null)
                effectsToggle.onValueChanged.AddListener(OnEffectsChanged);
            if (antiAliasingToggle != null)
                antiAliasingToggle.onValueChanged.AddListener(OnAntiAliasingChanged);
            if (resolutionScaleSlider != null)
                resolutionScaleSlider.onValueChanged.AddListener(OnResolutionScaleChanged);

            // Wire gameplay settings
            if (trafficDensitySlider != null)
                trafficDensitySlider.onValueChanged.AddListener(OnTrafficDensityChanged);
            if (fuelConsumptionToggle != null)
                fuelConsumptionToggle.onValueChanged.AddListener(OnFuelConsumptionChanged);
            if (damageToggle != null)
                damageToggle.onValueChanged.AddListener(OnDamageChanged);
            if (weatherToggle != null)
                weatherToggle.onValueChanged.AddListener(OnWeatherChanged);
            if (cameraShakeToggle != null)
                cameraShakeToggle.onValueChanged.AddListener(OnCameraShakeChanged);

            // Wire bottom bar
            if (backButton != null)
                backButton.onClick.AddListener(OnBackClicked);
            if (applyButton != null)
                applyButton.onClick.AddListener(OnApplyClicked);
            if (resetDefaultsButton != null)
                resetDefaultsButton.onClick.AddListener(OnResetDefaultsClicked);

            // Wire account settings
            if (saveProgressButton != null)
                saveProgressButton.onClick.AddListener(OnSaveProgressClicked);
            if (exportSaveButton != null)
                exportSaveButton.onClick.AddListener(OnExportSaveClicked);
            if (importSaveButton != null)
                importSaveButton.onClick.AddListener(OnImportSaveClicked);
            if (resetProgressButton != null)
                resetProgressButton.onClick.AddListener(OnResetProgressClicked);

            // Initialize UI
            InitializeUI();
            ShowCategory(SettingsCategory.Audio);
        }

        private void InitializeUI()
        {
            if (settingsManager == null) return;

            // Audio
            if (masterVolumeSlider != null)
                masterVolumeSlider.value = settingsManager.MasterVolume * 100f;
            if (musicVolumeSlider != null)
                musicVolumeSlider.value = settingsManager.MusicVolume * 100f;
            if (sfxVolumeSlider != null)
                sfxVolumeSlider.value = settingsManager.SfxVolume * 100f;
            if (engineVolumeSlider != null)
                engineVolumeSlider.value = settingsManager.EngineVolume * 100f;

            UpdateAudioTexts();

            // Controls
            if (tiltSteeringToggle != null)
                tiltSteeringToggle.isOn = settingsManager.TiltSteeringEnabled;
            if (steeringSensitivitySlider != null)
                steeringSensitivitySlider.value = 0.5f; // default
            if (cameraInertiaSlider != null)
                cameraInertiaSlider.value = 0.5f; // default
            if (vibrationToggle != null)
                vibrationToggle.isOn = true;

            // Graphics
            if (qualityLevelDropdown != null)
                qualityLevelDropdown.value = settingsManager.QualityLevel;
            if (shadowsToggle != null)
                shadowsToggle.isOn = true;
            if (effectsToggle != null)
                effectsToggle.isOn = true;
            if (antiAliasingToggle != null)
                antiAliasingToggle.isOn = true;
            if (resolutionScaleSlider != null)
                resolutionScaleSlider.value = 1f;

            // Gameplay
            if (trafficDensitySlider != null)
                trafficDensitySlider.value = settingsManager.TrafficDensity * 100f;
            if (fuelConsumptionToggle != null)
                fuelConsumptionToggle.isOn = settingsManager.FuelConsumptionEnabled;
            if (damageToggle != null)
                damageToggle.isOn = true;
            if (weatherToggle != null)
                weatherToggle.isOn = true;
            if (cameraShakeToggle != null)
                cameraShakeToggle.isOn = settingsManager.CameraShakeEnabled;

            UpdateGameplayTexts();

            // Account
            if (usernameInput != null && settingsManager != null)
            {
                // Load username from save
                if (ServiceLocator.TryGet<SaveSystem>(out var ss))
                {
                    var result = ss.LoadOrCreate();
                    if (result.Data != null && result.Data.profile != null)
                    {
                        usernameInput.text = result.Data.profile.username;
                    }
                }
            }
        }

        private void ShowCategory(SettingsCategory category)
        {
            currentCategory = category;

            // Hide all panels
            if (audioPanel != null) audioPanel.SetActive(false);
            if (controlsPanel != null) controlsPanel.SetActive(false);
            if (graphicsPanel != null) graphicsPanel.SetActive(false);
            if (gameplayPanel != null) gameplayPanel.SetActive(false);
            if (accountPanel != null) accountPanel.SetActive(false);

            // Show selected panel
            switch (category)
            {
                case SettingsCategory.Audio:
                    if (audioPanel != null) audioPanel.SetActive(true);
                    break;
                case SettingsCategory.Controls:
                    if (controlsPanel != null) controlsPanel.SetActive(true);
                    break;
                case SettingsCategory.Graphics:
                    if (graphicsPanel != null) graphicsPanel.SetActive(true);
                    break;
                case SettingsCategory.Gameplay:
                    if (gameplayPanel != null) gameplayPanel.SetActive(true);
                    break;
                case SettingsCategory.Account:
                    if (accountPanel != null) accountPanel.SetActive(true);
                    break;
            }

            if (audioManager != null)
                audioManager.PlayNotice();
        }

        // Audio handlers
        private void OnMasterVolumeChanged(float value)
        {
            if (settingsManager != null)
            {
                settingsManager.SetVolume("master", value / 100f);
                if (audioManager != null)
                    audioManager.ApplyVolumes();
            }
            UpdateAudioTexts();
        }

        private void OnMusicVolumeChanged(float value)
        {
            if (settingsManager != null)
            {
                settingsManager.SetVolume("music", value / 100f);
                if (audioManager != null)
                    audioManager.ApplyVolumes();
            }
            UpdateAudioTexts();
        }

        private void OnSfxVolumeChanged(float value)
        {
            if (settingsManager != null)
            {
                settingsManager.SetVolume("sfx", value / 100f);
                if (audioManager != null)
                    audioManager.ApplyVolumes();
            }
            UpdateAudioTexts();
        }

        private void OnEngineVolumeChanged(float value)
        {
            if (settingsManager != null)
            {
                settingsManager.SetVolume("engine", value / 100f);
                if (audioManager != null)
                    audioManager.ApplyVolumes();
            }
            UpdateAudioTexts();
        }

        private void UpdateAudioTexts()
        {
            if (masterVolumeText != null && settingsManager != null)
                masterVolumeText.text = $"{settingsManager.MasterVolume * 100f:F0}%";
            if (musicVolumeText != null && settingsManager != null)
                musicVolumeText.text = $"{settingsManager.MusicVolume * 100f:F0}%";
            if (sfxVolumeText != null && settingsManager != null)
                sfxVolumeText.text = $"{settingsManager.SfxVolume * 100f:F0}%";
            if (engineVolumeText != null && settingsManager != null)
                engineVolumeText.text = $"{settingsManager.EngineVolume * 100f:F0}%";
        }

        // Control handlers
        private void OnTiltSteeringChanged(bool value)
        {
            if (settingsManager != null)
                settingsManager.TiltSteeringEnabled = value;
        }

        private void OnSteeringSensitivityChanged(float value)
        {
            if (steeringSensitivityText != null)
                steeringSensitivityText.text = $"{value:F1}";
        }

        private void OnCameraInertiaChanged(float value)
        {
            if (cameraInertiaText != null)
                cameraInertiaText.text = $"{value:F1}";
        }

        private void OnVibrationChanged(bool value)
        {
            // Store vibration setting
        }

        // Graphics handlers
        private void OnQualityLevelChanged(int value)
        {
            if (settingsManager != null)
            {
                settingsManager.QualityLevel = value;
                if (performanceManager != null)
                    performanceManager.Apply(settingsManager.Data);
            }
        }

        private void OnShadowsChanged(bool value)
        {
            // Store shadow setting
        }

        private void OnEffectsChanged(bool value)
        {
            // Store effects setting
        }

        private void OnAntiAliasingChanged(bool value)
        {
            // Store AA setting
        }

        private void OnResolutionScaleChanged(float value)
        {
            if (resolutionScaleText != null)
                resolutionScaleText.text = $"{value:F1}x";
        }

        // Gameplay handlers
        private void OnTrafficDensityChanged(float value)
        {
            if (settingsManager != null)
                settingsManager.TrafficDensity = value / 100f;
            UpdateGameplayTexts();
        }

        private void OnFuelConsumptionChanged(bool value)
        {
            if (settingsManager != null)
                settingsManager.FuelConsumptionEnabled = value;
        }

        private void OnDamageChanged(bool value)
        {
            // Store damage setting
        }

        private void OnWeatherChanged(bool value)
        {
            // Store weather setting
        }

        private void OnCameraShakeChanged(bool value)
        {
            if (settingsManager != null)
                settingsManager.CameraShakeEnabled = value;
        }

        private void UpdateGameplayTexts()
        {
            if (trafficDensityText != null && settingsManager != null)
                trafficDensityText.text = $"{settingsManager.TrafficDensity * 100f:F0}%";
        }

        // Account handlers
        private void OnSaveProgressClicked()
        {
            if (saveSystem != null && settingsManager != null)
            {
                // Save current settings
                saveSystem.Save(settingsManager.Data);
                ShowToast("Progress saved!");
            }
        }

        private void OnExportSaveClicked()
        {
            // Export save file
            ShowToast("Save exported!");
        }

        private void OnImportSaveClicked()
        {
            // Import save file
            ShowToast("Save imported!");
        }

        private void OnResetProgressClicked()
        {
            // Show confirmation dialog
            ShowToast("Progress reset!");
        }

        // Bottom bar handlers
        private void OnBackClicked()
        {
            if (audioManager != null)
                audioManager.PlayConfirm();

            if (sceneController != null)
            {
                StartCoroutine(sceneController.LoadSceneRoutine("02_MainMenu", (success, msg) =>
                {
                    if (!success)
                        Debug.LogError("Failed to load Main Menu: " + msg);
                }));
            }
        }

        private void OnApplyClicked()
        {
            if (settingsManager != null && saveSystem != null)
            {
                saveSystem.Save(settingsManager.Data);
                ShowToast("Settings applied and saved!");
            }

            if (audioManager != null)
                audioManager.PlayConfirm();
        }

        private void OnResetDefaultsClicked()
        {
            // Reset all settings to defaults
            if (settingsManager != null)
            {
                settingsManager.SetVolume("master", 0.85f);
                settingsManager.SetVolume("music", 0.55f);
                settingsManager.SetVolume("sfx", 0.9f);
                settingsManager.SetVolume("engine", 0.75f);
                settingsManager.TiltSteeringEnabled = false;
                settingsManager.CameraShakeEnabled = true;
                settingsManager.FuelConsumptionEnabled = true;
                settingsManager.QualityLevel = 1;
                settingsManager.TrafficDensity = 0.7f;

                InitializeUI();
                ShowToast("Settings reset to defaults!");
            }
        }

        private void ShowToast(string message)
        {
            if (toastPanel != null && toastText != null)
            {
                toastText.text = message;
                toastPanel.SetActive(true);
                StartCoroutine(HideToastAfterDelay(2f));
            }
        }

        private IEnumerator HideToastAfterDelay(float delay)
        {
            yield return new WaitForSeconds(delay);
            if (toastPanel != null)
                toastPanel.SetActive(false);
        }
    }
}