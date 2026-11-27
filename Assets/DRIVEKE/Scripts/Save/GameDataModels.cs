using System;
using System.Collections.Generic;

namespace DRIVEKE.Save
{
    [Serializable]
    public sealed class PlayerProfileData
    {
        public string username = "Driver";
        public int level = 1;
        public int xp;
        public long cashKSh;
        public string selectedVehicleId = "mamba_100";
        public string selectedDriverId = "driver_default";
    }

    [Serializable]
    public sealed class GameSettingsData
    {
        public float masterVolume = 0.85f;
        public float musicVolume = 0.55f;
        public float sfxVolume = 0.9f;
        public float engineVolume = 0.75f;
        public bool fuelConsumptionEnabled = true;
        public bool tiltSteeringEnabled;
        public bool cameraShakeEnabled = true;
        public bool rainGripEnabled = true;
        public int qualityLevel = 1;
        public float trafficDensity = 0.7f;
    }

    [Serializable]
    public sealed class EconomyTransaction
    {
        public long sequence;
        public string reason;
        public long amountKSh;
        public long balanceAfterKSh;
        public string timestampUtc;
    }

    [Serializable]
    public sealed class SaveData
    {
        public int version = 1;
        public PlayerProfileData profile = new PlayerProfileData();
        public GameSettingsData settings = new GameSettingsData();
        public List<string> ownedVehicleIds = new List<string>();
        public List<string> completedMissionIds = new List<string>();
        public List<string> claimedRewardIds = new List<string>();
        public List<EconomyTransaction> ledger = new List<EconomyTransaction>();
        public long transactionSequence;
        public string lastSavedUtc = string.Empty;
    }
}
