using System.Collections;
using System.Collections.Generic;
using UnityEngine;
using DRIVEKE.Core;
using DRIVEKE.Save;

namespace DRIVEKE.Progress
{
    /// <summary>
    /// Manages player progression: XP, levels, unlocks.
    /// </summary>
    public sealed class ProgressionManager : MonoBehaviour
    {
        [Header("XP Thresholds")]
        public int[] levelThresholds = { 0, 1200, 3600, 8000, 16000 };

        [Header("Unlock Requirements")]
        public int vehicleUnlockLevel = 2;
        public int missionUnlockLevel = 2;
        public int cityDistrictUnlockLevel = 3;
        public int customizationUnlockLevel = 2;
        public int driverUnlockLevel = 3;
        public int upgradeUnlockLevel = 2;

        private PlayerProfileManager profileManager;

        private void Awake()
        {
            if (ServiceLocator.TryGet<PlayerProfileManager>(out var pm))
                profileManager = pm;
        }

        /// <summary>
        /// Grant XP to the player.
        /// </summary>
        public void GrantXp(int amount, string reason)
        {
            if (profileManager != null)
            {
                profileManager.GrantXp(amount, reason);
            }
        }

        /// <summary>
        /// Get the current player level.
        /// </summary>
        public int GetLevel()
        {
            return profileManager != null ? profileManager.Level : 1;
        }

        /// <summary>
        /// Get the current XP.
        /// </summary>
        public int GetXp()
        {
            return profileManager != null ? profileManager.Xp : 0;
        }

        /// <summary>
        /// Get the level progress (0-1).
        /// </summary>
        public float GetLevelProgress()
        {
            return profileManager != null ? profileManager.LevelProgress : 0f;
        }

        /// <summary>
        /// Get the rank name for a level.
        /// </summary>
        public string GetRankName(int level)
        {
            return PlayerProfileManager.RankName(level);
        }

        /// <summary>
        /// Check if a feature is unlocked at the current level.
        /// </summary>
        public bool IsFeatureUnlocked(string feature)
        {
            int level = GetLevel();

            switch (feature.ToLower())
            {
                case "vehicles": return level >= vehicleUnlockLevel;
                case "missions": return level >= missionUnlockLevel;
                case "citydistricts": return level >= cityDistrictUnlockLevel;
                case "customization": return level >= customizationUnlockLevel;
                case "drivers": return level >= driverUnlockLevel;
                case "upgrades": return level >= upgradeUnlockLevel;
                default: return true;
            }
        }

        /// <summary>
        /// Get the XP required for the next level.
        /// </summary>
        public int GetXpForNextLevel()
        {
            int level = GetLevel();
            if (level >= levelThresholds.Length)
                return 0; // max level

            return levelThresholds[level];
        }

        /// <summary>
        /// Get the XP required for the current level.
        /// </summary>
        public int GetXpForCurrentLevel()
        {
            int level = GetLevel();
            if (level <= 1) return 0;
            if (level > levelThresholds.Length) return levelThresholds[levelThresholds.Length - 1];

            return levelThresholds[level - 1];
        }
    }
}