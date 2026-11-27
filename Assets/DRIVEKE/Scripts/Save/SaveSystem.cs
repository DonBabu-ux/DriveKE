using System;
using System.IO;
using UnityEngine;
using DRIVEKE.Core;

namespace DRIVEKE.Save
{
    /// <summary>
    /// Handles saving and loading game data to/from disk.
    /// Uses JSON format for human-readable saves.
    /// </summary>
    public sealed class SaveSystem : MonoBehaviour
    {
        [Header("Save Settings")]
        public string saveFileName = "driveke_save.json";
        public bool autoSave = true;
        public float autoSaveInterval = 60f;

        private string savePath;
        private GameSaveData currentSaveData;
        private float autoSaveTimer = 0f;

        private void Awake()
        {
            savePath = Path.Combine(Application.persistentDataPath, saveFileName);
        }

        private void Start()
        {
            LoadGame();
        }

        private void Update()
        {
            if (autoSave)
            {
                autoSaveTimer += Time.deltaTime;
                if (autoSaveTimer >= autoSaveInterval)
                {
                    autoSaveTimer = 0f;
                    SaveGame();
                }
            }
        }

        /// <summary>
        /// Initialize the save system.
        /// </summary>
        public void Initialize()
        {
            savePath = Path.Combine(Application.persistentDataPath, saveFileName);
            LoadGame();
        }

        /// <summary>
        /// Save the current game state.
        /// </summary>
        public void SaveGame()
        {
            if (currentSaveData == null)
            {
                currentSaveData = CreateDefaultSaveData();
            }

            // Update save data from managers
            UpdateSaveData();

            try
            {
                string json = JsonUtility.ToJson(currentSaveData, true);
                File.WriteAllText(savePath, json);
                Debug.Log($"Game saved to: {savePath}");
            }
            catch (System.Exception e)
            {
                Debug.LogError($"Failed to save game: {e.Message}");
            }
        }

        /// <summary>
        /// Load the game state.
        /// </summary>
        public void LoadGame()
        {
            if (File.Exists(savePath))
            {
                try
                {
                    string json = File.ReadAllText(savePath);
                    currentSaveData = JsonUtility.FromJson<GameSaveData>(json);
                    ApplySaveData();
                    Debug.Log("Game loaded successfully.");
                }
                catch (System.Exception e)
                {
                    Debug.LogError($"Failed to load game: {e.Message}");
                    currentSaveData = CreateDefaultSaveData();
                }
            }
            else
            {
                Debug.Log("No save file found. Creating new save.");
                currentSaveData = CreateDefaultSaveData();
            }
        }

        /// <summary>
        /// Delete the save file.
        /// </summary>
        public void DeleteSave()
        {
            if (File.Exists(savePath))
            {
                File.Delete(savePath);
                currentSaveData = CreateDefaultSaveData();
                Debug.Log("Save file deleted.");
            }
        }

        /// <summary>
        /// Check if a save file exists.
        /// </summary>
        public bool HasSave()
        {
            return File.Exists(savePath);
        }

        /// <summary>
        /// Get the current save data.
        /// </summary>
        public GameSaveData GetSaveData()
        {
            return currentSaveData;
        }

        /// <summary>
        /// Set the current save data.
        /// </summary>
        public void SetSaveData(GameSaveData data)
        {
            currentSaveData = data;
        }

        private GameSaveData CreateDefaultSaveData()
        {
            return new GameSaveData
            {
                version = 1,
                profile = new PlayerProfileData
                {
                    username = "Driver",
                    level = 1,
                    xp = 0,
                    cashKSh = 0,
                    selectedVehicleId = "mamba_100",
                    selectedDriverId = "driver_default"
                },
                settings = new GameSettingsData
                {
                    masterVolume = 0.85f,
                    musicVolume = 0.55f,
                    sfxVolume = 0.9f,
                    engineVolume = 0.75f,
                    fuelConsumptionEnabled = true,
                    tiltSteeringEnabled = false,
                    cameraShakeEnabled = true,
                    rainGripEnabled = true,
                    qualityLevel = 1,
                    trafficDensity = 0.7f
                },
                ownedVehicleIds = new List<string> { "mamba_100" },
                completedMissionIds = new List<string>(),
                claimedRewardIds = new List<string>(),
                ledger = new List<EconomyTransaction>(),
                transactionSequence = 0,
                lastSavedUtc = System.DateTime.UtcNow.ToString("o")
            };
        }

        private void UpdateSaveData()
        {
            if (currentSaveData == null) return;

            // Update from managers
            if (ServiceLocator.TryGet<PlayerProfileManager>(out var profile))
            {
                currentSaveData.profile = profile.Data;
            }

            if (ServiceLocator.TryGet<SettingsManager>(out var settings))
            {
                currentSaveData.settings = settings.Data;
            }

            if (ServiceLocator.TryGet<VehicleManager>(out var vehicles))
            {
                currentSaveData.ownedVehicleIds = new List<string>(vehicles.OwnedVehicleIds);
            }

            currentSaveData.lastSavedUtc = System.DateTime.UtcNow.ToString("o");
        }

        private void ApplySaveData()
        {
            if (currentSaveData == null) return;

            // Apply to managers
            if (ServiceLocator.TryGet<PlayerProfileManager>(out var profile))
            {
                profile.ApplyData(currentSaveData.profile);
            }

            if (ServiceLocator.TryGet<SettingsManager>(out var settings))
            {
                settings.ApplyData(currentSaveData.settings);
            }

            if (ServiceLocator.TryGet<VehicleManager>(out var vehicles))
            {
                vehicles.ApplyOwnedVehicles(currentSaveData.ownedVehicleIds);
            }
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

    /// <summary>
    /// Game save data structure.
    /// </summary>
    [System.Serializable]
    public class GameSaveData
    {
        public int version = 1;
        public PlayerProfileData profile;
        public GameSettingsData settings;
        public List<string> ownedVehicleIds;
        public List<string> completedMissionIds;
        public List<string> claimedRewardIds;
        public List<EconomyTransaction> ledger;
        public long transactionSequence;
        public string lastSavedUtc;
    }
}