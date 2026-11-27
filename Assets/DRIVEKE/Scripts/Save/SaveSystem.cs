using System;
using System.IO;
using UnityEngine;

namespace DRIVEKE.Save
{
    public sealed class SaveResult
    {
        public SaveData Data;
        public bool WasCorrupt;
        public string Message;
    }

    /// <summary>
    /// JSON save management with backup-on-corruption and deterministic defaults.
    /// </summary>
    public sealed class SaveSystem
    {
        public const int CurrentVersion = 1;

        private readonly string _directory;
        private readonly string _filePath;

        public SaveSystem(string directory)
        {
            _directory = directory;
            _filePath = Path.Combine(directory, "profile.json");
        }

        public string FilePath => _filePath;

        public SaveResult LoadOrCreate()
        {
            Directory.CreateDirectory(_directory);

            if (!File.Exists(_filePath))
            {
                SaveData fresh = CreateFreshSave();
                Write(fresh);
                return new SaveResult { Data = fresh, WasCorrupt = false, Message = "New driver profile created." };
            }

            string raw = File.ReadAllText(_filePath);
            if (TryParse(raw, out SaveData parsed))
            {
                return new SaveResult { Data = parsed, WasCorrupt = false, Message = "Save integrity verified." };
            }

            string backupPath = _filePath + ".corrupt." + DateTime.UtcNow.Ticks;
            File.Copy(_filePath, backupPath, true);
            SaveData recovered = CreateFreshSave();
            Write(recovered);
            return new SaveResult
            {
                Data = recovered,
                WasCorrupt = true,
                Message = "Corrupt save backed up and recovered."
            };
        }

        public void Save(SaveData data)
        {
            if (data == null)
            {
                throw new ArgumentNullException(nameof(data));
            }

            data.lastSavedUtc = DateTime.UtcNow.ToString("o");
            Write(data);
        }

        public static SaveData CreateFreshSave()
        {
            SaveData data = new SaveData { version = CurrentVersion };
            Sanitize(data);
            return data;
        }

        public static bool TryParse(string json, out SaveData data)
        {
            data = null;
            if (string.IsNullOrWhiteSpace(json))
            {
                return false;
            }

            try
            {
                SaveData parsed = JsonUtility.FromJson<SaveData>(json);
                if (parsed == null || parsed.version != CurrentVersion)
                {
                    return false;
                }

                Sanitize(parsed);
                data = parsed;
                return true;
            }
            catch (Exception exception)
            {
                Debug.LogWarning("DRIVE KE save parse failed: " + exception.Message);
                return false;
            }
        }

        private static void Sanitize(SaveData data)
        {
            if (data.profile == null)
            {
                data.profile = new PlayerProfileData();
            }

            if (data.settings == null)
            {
                data.settings = new GameSettingsData();
            }

            if (string.IsNullOrWhiteSpace(data.profile.username))
            {
                data.profile.username = "Driver";
            }

            data.profile.level = Mathf.Clamp(data.profile.level, 1, 5);
            data.profile.xp = Mathf.Max(0, data.profile.xp);
            data.profile.cashKSh = Mathf.Max(0L, data.profile.cashKSh);

            if (string.IsNullOrWhiteSpace(data.profile.selectedVehicleId))
            {
                data.profile.selectedVehicleId = "mamba_100";
            }

            if (string.IsNullOrWhiteSpace(data.profile.selectedDriverId))
            {
                data.profile.selectedDriverId = "driver_default";
            }

            data.ownedVehicleIds = data.ownedVehicleIds ?? new System.Collections.Generic.List<string>();
            data.completedMissionIds = data.completedMissionIds ?? new System.Collections.Generic.List<string>();
            data.claimedRewardIds = data.claimedRewardIds ?? new System.Collections.Generic.List<string>();
            data.ledger = data.ledger ?? new System.Collections.Generic.List<EconomyTransaction>();
            data.transactionSequence = Mathf.Max(0L, data.transactionSequence);
            data.settings.masterVolume = Mathf.Clamp01(data.settings.masterVolume);
            data.settings.musicVolume = Mathf.Clamp01(data.settings.musicVolume);
            data.settings.sfxVolume = Mathf.Clamp01(data.settings.sfxVolume);
            data.settings.engineVolume = Mathf.Clamp01(data.settings.engineVolume);
            data.settings.qualityLevel = Mathf.Clamp(data.settings.qualityLevel, 0, 3);
            data.settings.trafficDensity = Mathf.Clamp01(data.settings.trafficDensity);
        }

        private void Write(SaveData data)
        {
            string temp = _filePath + ".tmp";
            File.WriteAllText(temp, JsonUtility.ToJson(data, true));
            File.Move(temp, _filePath, true);
        }
    }
}
