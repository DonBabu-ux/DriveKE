using System;
using DRIVEKE.Save;
using UnityEngine;

namespace DRIVEKE.Settings
{
    /// <summary>
    /// Runtime settings wrapper. Values are clamped before being applied so corrupted saves cannot break audio or rendering.
    /// </summary>
    public sealed class SettingsManager
    {
        private readonly GameSettingsData _data;

        public SettingsManager(GameSettingsData data)
        {
            _data = data ?? throw new ArgumentNullException(nameof(data));
            ApplyClamping();
        }

        public GameSettingsData Data => _data;
        public float MasterVolume => _data.masterVolume;
        public float MusicVolume => _data.musicVolume;
        public float SfxVolume => _data.sfxVolume;
        public float EngineVolume => _data.engineVolume;
        public bool FuelConsumptionEnabled => _data.fuelConsumptionEnabled;
        public bool TiltSteeringEnabled => _data.tiltSteeringEnabled;
        public bool CameraShakeEnabled => _data.cameraShakeEnabled;
        public bool RainGripEnabled => _data.rainGripEnabled;
        public int QualityLevel => _data.qualityLevel;
        public float TrafficDensity => _data.trafficDensity;

        public void SetVolume(string channel, float value)
        {
            float clamped = Mathf.Clamp01(value);
            switch (channel)
            {
                case "master": _data.masterVolume = clamped; break;
                case "music": _data.musicVolume = clamped; break;
                case "sfx": _data.sfxVolume = clamped; break;
                case "engine": _data.engineVolume = clamped; break;
                default: throw new ArgumentException("Unknown audio channel: " + channel, nameof(channel));
            }
        }

        private void ApplyClamping()
        {
            _data.masterVolume = Mathf.Clamp01(_data.masterVolume);
            _data.musicVolume = Mathf.Clamp01(_data.musicVolume);
            _data.sfxVolume = Mathf.Clamp01(_data.sfxVolume);
            _data.engineVolume = Mathf.Clamp01(_data.engineVolume);
            _data.qualityLevel = Mathf.Clamp(_data.qualityLevel, 0, 3);
            _data.trafficDensity = Mathf.Clamp01(_data.trafficDensity);
        }
    }
}
