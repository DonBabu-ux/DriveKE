using System.Collections;
using System.Collections.Generic;
using UnityEngine;
using DRIVEKE.Audio;
using DRIVEKE.Core;
using DRIVEKE.Drivers;
using DRIVEKE.Economy;
using DRIVEKE.Environment;
using DRIVEKE.Garage;
using DRIVEKE.Missions;
using DRIVEKE.Progress;
using DRIVEKE.Save;
using DRIVEKE.Settings;
using DRIVEKE.Traffic;
using DRIVEKE.UI;
using DRIVEKE.Vehicle;
using DRIVEKE.Weather;

namespace DRIVEKE.Core
{
    /// <summary>
    /// Central game manager. Initializes all subsystems and provides
    /// access to them throughout the game.
    /// </summary>
    public sealed class GameManager : MonoBehaviour
    {
        public static GameManager Instance { get; private set; }

        [Header("Core Systems")]
        public SaveSystem saveSystem;
        public PlayerProfileManager profileManager;
        public VehicleManager vehicleManager;
        public SettingsManager settingsManager;
        public EconomyManager economyManager;
        public ProgressionManager progressionManager;
        public AudioManager audioManager;
        public WeatherManager weatherManager;
        public TrafficManager trafficManager;
        public MissionManager missionManager;
        public ScoringSystem scoringSystem;
        public FuelSystem fuelSystem;
        public DamageSystem damageSystem;
        public DriverManager driverManager;
        public GarageManager garageManager;
        public DealershipManager dealershipManager;
        public DrivingSchoolManager drivingSchoolManager;
        public PauseMenuController pauseMenuController;
        public SettingsController settingsController;
        public MissionResultsController missionResultsController;
        public CityHUDController cityHUDController;
        public CameraController cameraController;
        public VehicleInputController vehicleInputController;
        public VehiclePhysicsController vehiclePhysicsController;

        [Header("State")]
        public bool isGamePaused = false;
        public bool isMissionActive = false;
        public string currentScene = "";

        private void Awake()
        {
            if (Instance != null && Instance != this)
            {
                Destroy(gameObject);
                return;
            }
            Instance = this;
            DontDestroyOnLoad(gameObject);
        }

        /// <summary>
        /// Initialize all game systems.
        /// </summary>
        public void Initialize()
        {
            // 1. Save System
            if (saveSystem == null)
                saveSystem = gameObject.AddComponent<SaveSystem>();
            saveSystem.Initialize();

            // 2. Settings
            if (settingsManager == null)
                settingsManager = gameObject.AddComponent<SettingsManager>();
            settingsManager.Initialize(saveSystem);

            // 3. Player Profile
            if (profileManager == null)
                profileManager = gameObject.AddComponent<PlayerProfileManager>();
            profileManager.Initialize(saveSystem);

            // 4. Vehicle Manager
            if (vehicleManager == null)
                vehicleManager = gameObject.AddComponent<VehicleManager>();
            vehicleManager.Initialize(profileManager);

            // 5. Economy
            if (economyManager == null)
                economyManager = gameObject.AddComponent<EconomyManager>();
            economyManager.Initialize(profileManager);

            // 6. Progression
            if (progressionManager == null)
                progressionManager = gameObject.AddComponent<ProgressionManager>();
            progressionManager.Initialize(profileManager);

            // 7. Audio
            if (audioManager == null)
                audioManager = gameObject.AddComponent<AudioManager>();
            audioManager.Initialize(settingsManager);

            // 8. Weather
            if (weatherManager == null)
                weatherManager = gameObject.AddComponent<WeatherManager>();
            weatherManager.Initialize(settingsManager);

            // 9. Traffic
            if (trafficManager == null)
                trafficManager = gameObject.AddComponent<TrafficManager>();
            trafficManager.Initialize();

            // 10. Mission
            if (missionManager == null)
                missionManager = gameObject.AddComponent<MissionManager>();
            missionManager.Initialize();

            // 11. Scoring
            if (scoringSystem == null)
                scoringSystem = gameObject.AddComponent<ScoringSystem>();
            scoringSystem.Initialize();

            // 12. Fuel
            if (fuelSystem == null)
                fuelSystem = gameObject.AddComponent<FuelSystem>();
            fuelSystem.Initialize();

            // 13. Damage
            if (damageSystem == null)
                damageSystem = gameObject.AddComponent<DamageSystem>();
            damageSystem.Initialize();

            // 14. Drivers
            if (driverManager == null)
                driverManager = gameObject.AddComponent<DriverManager>();
            driverManager.Initialize();

            // Register with ServiceLocator
            ServiceLocator.Register(saveSystem);
            ServiceLocator.Register(settingsManager);
            ServiceLocator.Register(profileManager);
            ServiceLocator.Register(vehicleManager);
            ServiceLocator.Register(economyManager);
            ServiceLocator.Register(progressionManager);
            ServiceLocator.Register(audioManager);
            ServiceLocator.Register(weatherManager);
            ServiceLocator.Register(trafficManager);
            ServiceLocator.Register(missionManager);
            ServiceLocator.Register(scoringSystem);
            ServiceLocator.Register(fuelSystem);
            ServiceLocator.Register(damageSystem);
            ServiceLocator.Register(driverManager);

            GameEvents.RaiseSystemNotice("All systems initialized");
        }

        /// <summary>
        /// Pause the game.
        /// </summary>
        public void PauseGame()
        {
            isGamePaused = true;
            Time.timeScale = 0f;

            if (audioManager != null)
                audioManager.ApplyVolumes();

            GameEvents.RaiseSystemNotice("Game paused");
        }

        /// <summary>
        /// Resume the game.
        /// </summary>
        public void ResumeGame()
        {
            isGamePaused = false;
            Time.timeScale = 1f;

            if (audioManager != null)
                audioManager.ApplyVolumes();

            GameEvents.RaiseSystemNotice("Game resumed");
        }

        /// <summary>
        /// Save the game.
        /// </summary>
        public void SaveGame()
        {
            if (saveSystem != null)
            {
                saveSystem.Save(saveSystem.LoadOrCreate().Data);
            }
        }

        /// <summary>
        /// Load a scene.
        /// </summary>
        public void LoadScene(string sceneName)
        {
            currentScene = sceneName;
            UnityEngine.SceneManagement.SceneManager.LoadScene(sceneName);
        }

        private void OnDestroy()
        {
            // Save on destroy
            SaveGame();
        }

        private void OnApplicationPause(bool pause)
        {
            if (pause)
            {
                SaveGame();
            }
        }

        private void OnApplicationQuit()
        {
            SaveGame();
        }
    }
}