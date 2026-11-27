using System.Collections;
using System.Collections.Generic;
using UnityEngine;
using DRIVEKE.Core;

namespace DRIVEKE.Garage
{
    /// <summary>
    /// Manages performance upgrades for vehicles: engine, brakes, tires, suspension, transmission.
    /// </summary>
    public sealed class GaragePerformanceManager : MonoBehaviour
    {
        [Header("Upgrade Costs")]
        public long engineUpgradeCost = 50000;
        public long brakeUpgradeCost = 30000;
        public long tireUpgradeCost = 20000;
        public long suspensionUpgradeCost = 25000;
        public long transmissionUpgradeCost = 40000;

        [Header("Upgrade Multipliers")]
        public float engineTorqueMultiplier = 1.2f;
        public float brakeForceMultiplier = 1.3f;
        public float tireGripMultiplier = 1.15f;
        public float suspensionStiffnessMultiplier = 1.1f;
        public float gearRatioMultiplier = 1.05f;

        private Dictionary<string, Dictionary<string, int>> upgradeLevels = new Dictionary<string, Dictionary<string, int>>();

        private void Awake()
        {
            // Initialize upgrade levels
        }

        /// <summary>
        /// Get the current upgrade level for a part.
        /// </summary>
        public int GetUpgradeLevel(string vehicleId, string part)
        {
            if (upgradeLevels.TryGetValue(vehicleId, out var levels))
            {
                if (levels.TryGetValue(part, out int level))
                {
                    return level;
                }
            }
            return 0; // base level
        }

        /// <summary>
        /// Upgrade a performance part. Returns true if successful.
        /// </summary>
        public bool UpgradePart(string vehicleId, string part, int newLevel)
        {
            if (string.IsNullOrEmpty(vehicleId) || string.IsNullOrEmpty(part)) return false;

            // Get current level
            int currentLevel = GetUpgradeLevel(vehicleId, part);

            // Validate new level
            if (newLevel <= currentLevel) return false;

            // Calculate cost
            long cost = GetUpgradeCost(part, newLevel - currentLevel);

            // Check if player can afford
            if (ServiceLocator.TryGet<EconomyManager>(out var economy))
            {
                if (!economy.CanAfford(cost)) return false;
                if (!economy.Spend(cost, $"Performance upgrade: {part} level {newLevel}")) return false;
            }

            // Apply upgrade
            if (!upgradeLevels.ContainsKey(vehicleId))
            {
                upgradeLevels[vehicleId] = new Dictionary<string, int>();
            }
            upgradeLevels[vehicleId][part] = newLevel;

            GameEvents.RaiseSystemNotice($"Upgraded {part} to level {newLevel}");

            return true;
        }

        /// <summary>
        /// Get the cost for upgrading a part by a certain number of levels.
        /// </summary>
        public long GetUpgradeCost(string part, int levels)
        {
            long baseCost = 0;
            switch (part.ToLower())
            {
                case "engine": baseCost = engineUpgradeCost; break;
                case "brakes": baseCost = brakeUpgradeCost; break;
                case "tires": baseCost = tireUpgradeCost; break;
                case "suspension": baseCost = suspensionUpgradeCost; break;
                case "transmission": baseCost = transmissionUpgradeCost; break;
                default: return 0;
            }

            return baseCost * levels;
        }

        /// <summary>
        /// Get the performance multiplier for a part at a given level.
        /// </summary>
        public float GetPerformanceMultiplier(string part, int level)
        {
            float multiplier = 1f;
            switch (part.ToLower())
            {
                case "engine":
                    multiplier = Mathf.Pow(engineTorqueMultiplier, level);
                    break;
                case "brakes":
                    multiplier = Mathf.Pow(brakeForceMultiplier, level);
                    break;
                case "tires":
                    multiplier = Mathf.Pow(tireGripMultiplier, level);
                    break;
                case "suspension":
                    multiplier = Mathf.Pow(suspensionStiffnessMultiplier, level);
                    break;
                case "transmission":
                    multiplier = Mathf.Pow(gearRatioMultiplier, level);
                    break;
            }
            return multiplier;
        }

        /// <summary>
        /// Get all upgrade levels for a vehicle.
        /// </summary>
        public Dictionary<string, int> GetAllUpgrades(string vehicleId)
        {
            if (upgradeLevels.TryGetValue(vehicleId, out var levels))
            {
                return new Dictionary<string, int>(levels);
            }
            return new Dictionary<string, int>();
        }
    }
}