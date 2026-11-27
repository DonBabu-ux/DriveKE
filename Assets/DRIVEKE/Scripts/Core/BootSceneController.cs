using System.Collections;
using System.Collections.Generic;
using UnityEngine;
using UnityEngine.SceneManagement;
using DRIVEKE.Audio;
using DRIVEKE.Core;
using DRIVEKE.Drivers;
using DRIVEKE.Economy;
using DRIVEKE.Environment;
using DRIVEKE.Garage;
using DRIVEKE.Missions;
using DRIVEKE.Pedestrians;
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
    /// Boot scene controller. Initializes all game systems and transitions to Main Menu.
    /// </summary>
    public sealed class BootSceneController : MonoBehaviour
    {
        [Header("Initialization")]
        public float minimumLoadTime = 2f;
        public string nextScene = "02_MainMenu";

        [Header("UI")]
        public TextMeshProUGUI loadingText;
        public Slider loadingSlider;
        public TextMeshProUGUI statusText;

        private float loadProgress = 0f;
        private bool isLoading = true;

        private void Start()
        {
            StartCoroutine(InitializeGame());
        }

        private IEnumerator InitializeGame()
        {
            float startTime = Time.time;

            // Step 1: Initialize Save System
            UpdateLoadingStatus("Initializing save system...", 0.1f);
            yield return null;

            if (ServiceLocator.TryGet<SaveSystem>(out var saveSystem))
            {
                saveSystem.Initialize();
            }
            else
            {
                var saveGo = new GameObject("SaveSystem");
                saveSystem = saveGo.AddComponent<SaveSystem>();
                ServiceLocator.Register(saveSystem);
                saveSystem.Initialize();
            }

            // Step 2: Initialize Settings
            UpdateLoadingStatus("Loading settings...", 0.2f);
            yield return null;

            if (ServiceLocator.TryGet<SettingsManager>(out var settings))
            {
                settings.Initialize(saveSystem);
            }
            else
            {
                var settingsGo = new GameObject("SettingsManager");
                settings = settingsGo.AddComponent<SettingsManager>();
                ServiceLocator.Register(settings);
                settings.Initialize(saveSystem);
            }

            // Step 3: Initialize Player Profile
            UpdateLoadingStatus("Loading player profile...", 0.3f);
            yield return null;

            if (ServiceLocator.TryGet<PlayerProfileManager>(out var profile))
            {
                profile.Initialize(saveSystem);
            }
            else
            {
                var profileGo = new GameObject("PlayerProfileManager");
                profile = profileGo.AddComponent<PlayerProfileManager>();
                ServiceLocator.Register(profile);
                profile.Initialize(saveSystem);
            }

            // Step 4: Initialize Vehicle Manager
            UpdateLoadingStatus("Loading vehicles...", 0.4f);
            yield return null;

            if (ServiceLocator.TryGet<VehicleManager>(out var vehicles))
            {
                vehicles.Initialize(profile);
            }
            else
            {
                var vehicleGo = new GameObject("VehicleManager");
                vehicles = vehicleGo.AddComponent<VehicleManager>();
                ServiceLocator.Register(vehicles);
                vehicles.Initialize(profile);
            }

            // Step 5: Initialize Economy
            UpdateLoadingStatus("Initializing economy...", 0.5f);
            yield return null;

            if (ServiceLocator.TryGet<EconomyManager>(out var economy))
            {
                economy.Initialize(profile);
            }
            else
            {
                var economyGo = new GameObject("EconomyManager");
                economy = economyGo.AddComponent<EconomyManager>();
                ServiceLocator.Register(economy);
                economy.Initialize(profile);
            }

            // Step 6: Initialize Progression
            UpdateLoadingStatus("Loading progression...", 0.6f);
            yield return null;

            if (ServiceLocator.TryGet<ProgressionManager>(out var progression))
            {
                progression.Initialize(profile);
            }
            else
            {
                var progressionGo = new GameObject("ProgressionManager");
                progression = progressionGo.AddComponent<ProgressionManager>();
                ServiceLocator.Register(progression);
                progression.Initialize(profile);
            }

            // Step 7: Initialize Audio
            UpdateLoadingStatus("Initializing audio...", 0.7f);
            yield return null;

            if (ServiceLocator.TryGet<AudioManager>(out var audio))
            {
                audio.Initialize(settings);
            }
            else
            {
                var audioGo = new GameObject("AudioManager");
                audio = audioGo.AddComponent<AudioManager>();
                ServiceLocator.Register(audio);
                audio.Initialize(settings);
            }

            // Step 8: Initialize Weather
            UpdateLoadingStatus("Loading weather...", 0.8f);
            yield return null;

            if (ServiceLocator.TryGet<WeatherManager>(out var weather))
            {
                weather.Initialize(settings);
            }
            else
            {
                var weatherGo = new GameObject("WeatherManager");
                weather = weatherGo.AddComponent<WeatherManager>();
                ServiceLocator.Register(weather);
                weather.Initialize(settings);
            }

            // Step 9: Initialize Traffic
            UpdateLoadingStatus("Loading traffic...", 0.85f);
            yield return null;

            if (ServiceLocator.TryGet<TrafficManager>(out var traffic))
            {
                traffic.Initialize();
            }
            else
            {
                var trafficGo = new GameObject("TrafficManager");
                traffic = trafficGo.AddComponent<TrafficManager>();
                ServiceLocator.Register(traffic);
                traffic.Initialize();
            }

            // Step 10: Initialize Mission
            UpdateLoadingStatus("Loading missions...", 0.9f);
            yield return null;

            if (ServiceLocator.TryGet<MissionManager>(out var mission))
            {
                mission.Initialize();
            }
            else
            {
                var missionGo = new GameObject("MissionManager");
                mission = missionGo.AddComponent<MissionManager>();
                ServiceLocator.Register(mission);
                mission.Initialize();
            }

            // Step 11: Initialize Scoring
            UpdateLoadingStatus("Loading scoring...", 0.95f);
            yield return null;

            if (ServiceLocator.TryGet<ScoringSystem>(out var scoring))
            {
                scoring.Initialize();
            }
            else
            {
                var scoringGo = new GameObject("ScoringSystem");
                scoring = scoringGo.AddComponent<ScoringSystem>();
                ServiceLocator.Register(scoring);
                scoring.Initialize();
            }

            // Step 12: Initialize Damage
            UpdateLoadingStatus("Loading damage system...", 0.97f);
            yield return null;

            if (ServiceLocator.TryGet<DamageSystem>(out var damage))
            {
                damage.Initialize();
            }
            else
            {
                var damageGo = new GameObject("DamageSystem");
                damage = damageGo.AddComponent<DamageSystem>();
                ServiceLocator.Register(damage);
                damage.Initialize();
            }

            // Step 13: Initialize Drivers
            UpdateLoadingStatus("Loading drivers...", 0.99f);
            yield return null;

            if (ServiceLocator.TryGet<DriverManager>(out var drivers))
            {
                drivers.Initialize();
            }
            else
            {
                var driversGo = new GameObject("DriverManager");
                drivers = driversGo.AddComponent<DriverManager>();
                ServiceLocator.Register(drivers);
                drivers.Initialize();
            }

            // Ensure minimum load time
            float elapsed = Time.time - startTime;
            if (elapsed < minimumLoadTime)
            {
                yield return new WaitForSeconds(minimumLoadTime - elapsed);
            }

            // Complete
            UpdateLoadingStatus("Ready!", 1f);
            yield return new WaitForSeconds(0.5f);

            // Transition to next scene
            isLoading = false;
            SceneManager.LoadScene(nextScene);
        }

        private void UpdateLoadingStatus(string status, float progress)
        {
            loadProgress = progress;
            if (statusText != null)
                statusText.text = status;
            if (loadingSlider != null)
                loadingSlider.value = progress;
            if (loadingText != null)
                loadingText.text = $"{Mathf.RoundToInt(progress * 100f)}%";
        }
    }
}