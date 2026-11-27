using System.Collections;
using System.Collections.Generic;
using UnityEngine;
using DRIVEKE.Core;
using DRIVEKE.Save;

namespace DRIVEKE.Drivers
{
    /// <summary>
    /// Manages selectable drivers: models, avatars, outfits, unlock status.
    /// </summary>
    public sealed class DriverManager : MonoBehaviour
    {
        [Header("Driver Definitions")]
        public List<DriverDefinition> drivers = new List<DriverDefinition>();

        [Header("Default Driver")]
        public string defaultDriverId = "driver_default";

        private Dictionary<string, DriverDefinition> driverLookup = new Dictionary<string, DriverDefinition>();
        private string selectedDriverId;

        private void Awake()
        {
            // Build lookup
            foreach (var driver in drivers)
            {
                driverLookup[driver.id] = driver;
            }

            // Load selected driver from save
            if (ServiceLocator.TryGet<SaveSystem>(out var saveSystem))
            {
                var result = saveSystem.LoadOrCreate();
                if (result.Data != null && result.Data.profile != null)
                {
                    selectedDriverId = result.Data.profile.selectedDriverId;
                }
            }

            if (string.IsNullOrEmpty(selectedDriverId))
            {
                selectedDriverId = defaultDriverId;
            }
        }

        /// <summary>
        /// Get all available drivers.
        /// </summary>
        public List<DriverDefinition> GetAllDrivers()
        {
            return new List<DriverDefinition>(drivers);
        }

        /// <summary>
        /// Get a driver by ID.
        /// </summary>
        public DriverDefinition GetDriver(string driverId)
        {
            if (driverLookup.TryGetValue(driverId, out var driver))
            {
                return driver;
            }
            return null;
        }

        /// <summary>
        /// Get the currently selected driver.
        /// </summary>
        public DriverDefinition GetSelectedDriver()
        {
            return GetDriver(selectedDriverId);
        }

        /// <summary>
        /// Get the selected driver ID.
        /// </summary>
        public string GetSelectedDriverId()
        {
            return selectedDriverId;
        }

        /// <summary>
        /// Select a driver.
        /// </summary>
        public bool SelectDriver(string driverId)
        {
            var driver = GetDriver(driverId);
            if (driver == null) return false;
            if (!driver.isUnlocked) return false;

            selectedDriverId = driverId;

            // Update save data
            if (ServiceLocator.TryGet<SaveSystem>(out var saveSystem))
            {
                var result = saveSystem.LoadOrCreate();
                if (result.Data != null && result.Data.profile != null)
                {
                    result.Data.profile.selectedDriverId = driverId;
                    saveSystem.Save(result.Data);
                }
            }

            GameEvents.RaiseSystemNotice($"Selected driver: {driver.name}");
            return true;
        }

        /// <summary>
        /// Unlock a driver. Returns true if successful.
        /// </summary>
        public bool UnlockDriver(string driverId)
        {
            var driver = GetDriver(driverId);
            if (driver == null) return false;
            if (driver.isUnlocked) return true;

            // Check if player can afford unlock cost
            if (ServiceLocator.TryGet<EconomyManager>(out var economy))
            {
                if (!economy.CanAfford(driver.unlockCost)) return false;
                if (!economy.Spend(driver.unlockCost, $"Unlock driver: {driver.name}")) return false;
            }

            driver.isUnlocked = true;

            // Update save data
            if (ServiceLocator.TryGet<SaveSystem>(out var saveSystem))
            {
                var result = saveSystem.LoadOrCreate();
                if (result.Data != null)
                {
                    // Mark as unlocked in save data
                    // In a real implementation, this would be tracked per driver
                    saveSystem.Save(result.Data);
                }
            }

            GameEvents.RaiseSystemNotice($"Unlocked driver: {driver.name}!");
            return true;
        }

        /// <summary>
        /// Check if a driver is unlocked.
        /// </summary>
        public bool IsUnlocked(string driverId)
        {
            var driver = GetDriver(driverId);
            return driver != null && driver.isUnlocked;
        }

        /// <summary>
        /// Initialize default drivers if none exist.
        /// </summary>
        public void InitializeDefaultDrivers()
        {
            if (drivers.Count > 0) return;

            drivers.Add(new DriverDefinition
            {
                id = "driver_default",
                name = "Alex",
                gender = "Male",
                skinTone = "Medium",
                hairStyle = "Short",
                outfit = "Casual",
                unlockCost = 0,
                isUnlocked = true,
                modelPrefab = null
            });

            drivers.Add(new DriverDefinition
            {
                id = "driver_female_01",
                name = "Sarah",
                gender = "Female",
                skinTone = "Light",
                hairStyle = "Long",
                outfit = "Sport",
                unlockCost = 5000,
                isUnlocked = false,
                modelPrefab = null
            });

            drivers.Add(new DriverDefinition
            {
                id = "driver_male_02",
                name = "James",
                gender = "Male",
                skinTone = "Dark",
                hairStyle = "Bald",
                outfit = "Formal",
                unlockCost = 8000,
                isUnlocked = false,
                modelPrefab = null
            });

            drivers.Add(new DriverDefinition
            {
                id = "driver_female_02",
                name = "Grace",
                gender = "Female",
                skinTone = "Medium",
                hairStyle = "Braided",
                outfit = "Casual",
                unlockCost = 10000,
                isUnlocked = false,
                modelPrefab = null
            });
        }
    }

    /// <summary>
    /// Driver definition data structure.
    /// </summary>
    [System.Serializable]
    public class DriverDefinition
    {
        public string id;
        public string name;
        public string gender;
        public string skinTone;
        public string hairStyle;
        public string outfit;
        public long unlockCost;
        public bool isUnlocked;
        public GameObject modelPrefab;
        public GameObject avatarPrefab;
    }
}