using DRIVEKE.Audio;
using DRIVEKE.Optimization;
using DRIVEKE.Profile;
using DRIVEKE.Save;
using DRIVEKE.Settings;
using DRIVEKE.Vehicle;
using UnityEngine;

namespace DRIVEKE.Core
{
    /// <summary>
    /// Owns cross-scene game state. Created by the boot screen, never by a gameplay screen.
    /// </summary>
    public sealed class GameManager : MonoBehaviour
    {
        public static GameManager Instance { get; private set; }

        /// <summary>
        /// Boot owns lifecycle. Called before a fresh service graph is registered.
        /// </summary>
        public static void ResetForBoot()
        {
            if (Instance != null)
            {
                DestroyImmediate(Instance.gameObject);
                Instance = null;
            }
        }

        public bool IsReady { get; private set; }
        public SaveData SaveData { get; private set; }
        public PlayerProfileManager Profile { get; private set; }
        public VehicleManager Vehicles { get; private set; }
        public SettingsManager Settings { get; private set; }
        public AudioManager Audio { get; private set; }
        public PerformanceManager Performance { get; private set; }

        private void Awake()
        {
            if (Instance != null && Instance != this)
            {
                Destroy(gameObject);
                return;
            }

            Instance = this;
            DontDestroyOnLoad(gameObject);
        }

        public void Initialize(
            SaveData saveData,
            PlayerProfileManager profile,
            VehicleManager vehicles,
            SettingsManager settings,
            AudioManager audio,
            PerformanceManager performance)
        {
            SaveData = saveData;
            Profile = profile;
            Vehicles = vehicles;
            Settings = settings;
            Audio = audio;
            Performance = performance;
            IsReady = true;

            GameEvents.RaiseSystemNotice("DRIVE KE services ready");
        }

        public void Persist()
        {
            if (SaveData == null)
            {
                return;
            }

            ServiceLocator.Get<SaveSystem>().Save(SaveData);
        }
    }
}
