using System;
using UnityEngine;

namespace DRIVEKE.Core
{
    /// <summary>
    /// Lightweight event bus used by DRIVE KE systems. No system holds direct references to UI screens.
    /// </summary>
    public static class GameEvents
    {
        public static event Action<string, float> BootProgressChanged;
        public static event Action<int, int> PlayerXpChanged;
        public static event Action<long> PlayerCashChanged;
        public static event Action<string> VehicleSelected;
        public static event Action<string> SystemNotice;

        public static void RaiseBootProgress(string stepLabel, float normalizedProgress)
        {
            BootProgressChanged?.Invoke(stepLabel, Mathf.Clamp01(normalizedProgress));
        }

        public static void RaisePlayerXpChanged(int level, int xp)
        {
            PlayerXpChanged?.Invoke(level, xp);
        }

        public static void RaisePlayerCashChanged(long cashKSh)
        {
            PlayerCashChanged?.Invoke(cashKSh);
        }

        public static void RaiseVehicleSelected(string vehicleId)
        {
            VehicleSelected?.Invoke(vehicleId);
        }

        public static void RaiseSystemNotice(string message)
        {
            SystemNotice?.Invoke(message);
        }
    }
}
