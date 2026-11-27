using System.Collections;
using System.Collections.Generic;
using UnityEngine;
using DRIVEKE.Core;
using DRIVEKE.Save;

namespace DRIVEKE.Garage
{
    /// <summary>
    /// Manages the in-game economy: cash (KSh), transactions, validation.
    /// </summary>
    public sealed class EconomyManager : MonoBehaviour
    {
        [Header("Economy Settings")]
        public long startingCash = 0;
        public long maxCash = 999999999;

        private SaveData saveData;
        private PlayerProfileManager profileManager;

        private void Awake()
        {
            if (ServiceLocator.TryGet<PlayerProfileManager>(out var pm))
                profileManager = pm;
            if (ServiceLocator.TryGet<SaveSystem>(out var ss))
            {
                var result = ss.LoadOrCreate();
                saveData = result.Data;
            }
        }

        public long CashKSh => profileManager != null ? profileManager.CashKSh : (saveData?.profile?.cashKSh ?? startingCash);

        /// <summary>
        /// Check if player can afford a certain amount.
        /// </summary>
        public bool CanAfford(long amount)
        {
            return CashKSh >= amount;
        }

        /// <summary>
        /// Spend money. Returns true if successful.
        /// </summary>
        public bool Spend(long amount, string reason)
        {
            if (profileManager != null)
            {
                bool success = profileManager.Spend(amount, reason);
                if (success)
                {
                    GameEvents.RaisePlayerCashChanged(profileManager.CashKSh);
                }
                return success;
            }

            // Fallback to saveData
            if (saveData != null && saveData.profile != null)
            {
                if (saveData.profile.cashKSh >= amount)
                {
                    saveData.profile.cashKSh -= amount;
                    GameEvents.RaisePlayerCashChanged(saveData.profile.cashKSh);
                    return true;
                }
            }

            return false;
        }

        /// <summary>
        /// Earn money. Returns true if successful.
        /// </summary>
        public bool Earn(long amount, string reason)
        {
            if (profileManager != null)
            {
                // Use EarnOnce with a unique reward ID to prevent duplicates
                string rewardId = $"earn_{System.DateTime.UtcNow.Ticks}";
                bool success = profileManager.EarnOnce(rewardId, amount, reason);
                if (success)
                {
                    GameEvents.RaisePlayerCashChanged(profileManager.CashKSh);
                }
                return success;
            }

            // Fallback to saveData
            if (saveData != null && saveData.profile != null)
            {
                saveData.profile.cashKSh += amount;
                if (saveData.profile.cashKSh > maxCash)
                    saveData.profile.cashKSh = maxCash;
                GameEvents.RaisePlayerCashChanged(saveData.profile.cashKSh);
                return true;
            }

            return false;
        }

        /// <summary>
        /// Earn money with a specific reward ID (prevents duplicate rewards).
        /// </summary>
        public bool EarnOnce(string rewardId, long amount, string reason)
        {
            if (profileManager != null)
            {
                bool success = profileManager.EarnOnce(rewardId, amount, reason);
                if (success)
                {
                    GameEvents.RaisePlayerCashChanged(profileManager.CashKSh);
                }
                return success;
            }

            return false;
        }

        /// <summary>
        /// Get the current cash balance.
        /// </summary>
        public long GetCash()
        {
            return CashKSh;
        }
    }
}