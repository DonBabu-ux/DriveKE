using System;
using System.Collections.Generic;
using System.Globalization;
using DRIVEKE.Core;
using DRIVEKE.Save;
using UnityEngine;

namespace DRIVEKE.Profile
{
    /// <summary>
    /// Live profile state. All XP/cash mutations go through this class and are persisted by GameManager.
    /// </summary>
    public sealed class PlayerProfileManager
    {
        private static readonly int[] LevelThresholds = { 0, 1200, 3600, 8000, 16000 };

        private readonly SaveData _saveData;
        private readonly HashSet<string> _claimedRewards;

        public PlayerProfileManager(SaveData saveData)
        {
            _saveData = saveData ?? throw new ArgumentNullException(nameof(saveData));
            _claimedRewards = new HashSet<string>(_saveData.claimedRewardIds, StringComparer.Ordinal);
        }

        public PlayerProfileData Data => _saveData.profile;
        public int Level => _saveData.profile.level;
        public int Xp => _saveData.profile.xp;
        public long CashKSh => _saveData.profile.cashKSh;
        public string Username => _saveData.profile.username;
        public string SelectedVehicleId => _saveData.profile.selectedVehicleId;

        public float LevelProgress
        {
            get
            {
                if (Level >= 5)
                {
                    return 1f;
                }

                int current = LevelThresholds[Level - 1];
                int next = LevelThresholds[Level];
                return Mathf.Clamp01((Xp - current) / (float)(next - current));
            }
        }

        public void GrantXp(int amount, string reason)
        {
            if (amount <= 0)
            {
                return;
            }

            int oldLevel = Level;
            _saveData.profile.xp += amount;
            _saveData.profile.level = CalculateLevel(_saveData.profile.xp);
            GameEvents.RaisePlayerXpChanged(Level, Xp);

            if (Level > oldLevel)
            {
                GameEvents.RaiseSystemNotice("Level up: " + RankName(Level));
            }

            if (!string.IsNullOrEmpty(reason))
            {
                GameEvents.RaiseSystemNotice(reason + " +" + amount.ToString("N0", CultureInfo.InvariantCulture) + " XP");
            }
        }

        public bool CanAfford(long amountKSh)
        {
            return amountKSh >= 0 && CashKSh >= amountKSh;
        }

        public bool Spend(long amountKSh, string reason)
        {
            if (!CanAfford(amountKSh))
            {
                return false;
            }

            _saveData.profile.cashKSh -= amountKSh;
            RecordTransaction(reason, -amountKSh);
            GameEvents.RaisePlayerCashChanged(CashKSh);
            return true;
        }

        public bool EarnOnce(string rewardId, long amountKSh, string reason)
        {
            if (string.IsNullOrEmpty(rewardId) || amountKSh <= 0 || _claimedRewards.Contains(rewardId))
            {
                return false;
            }

            _claimedRewards.Add(rewardId);
            _saveData.claimedRewardIds.Add(rewardId);
            _saveData.profile.cashKSh += amountKSh;
            RecordTransaction(reason, amountKSh);
            GameEvents.RaisePlayerCashChanged(CashKSh);
            return true;
        }

        public void SelectVehicle(string vehicleId)
        {
            _saveData.profile.selectedVehicleId = vehicleId;
            GameEvents.RaiseVehicleSelected(vehicleId);
        }

        public static string RankName(int level)
        {
            switch (Mathf.Clamp(level, 1, 5))
            {
                case 1: return "LEARNER";
                case 2: return "LICENSED DRIVER";
                case 3: return "PROFESSIONAL DRIVER";
                case 4: return "TAXI DRIVER";
                default: return "ELITE DRIVER";
            }
        }

        public static int CalculateLevel(int xp)
        {
            int level = 1;
            for (int i = 1; i < LevelThresholds.Length; i++)
            {
                if (xp >= LevelThresholds[i])
                {
                    level = i + 1;
                }
            }

            return level;
        }

        private void RecordTransaction(string reason, long amount)
        {
            _saveData.transactionSequence++;
            _saveData.ledger.Add(new EconomyTransaction
            {
                sequence = _saveData.transactionSequence,
                reason = string.IsNullOrEmpty(reason) ? "Unspecified" : reason,
                amountKSh = amount,
                balanceAfterKSh = _saveData.profile.cashKSh,
                timestampUtc = DateTime.UtcNow.ToString("o")
            });
        }
    }
}
