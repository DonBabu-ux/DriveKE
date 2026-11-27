using DRIVEKE.Settings;
using UnityEngine;

namespace DRIVEKE.Optimization
{
    /// <summary>
    /// Android-first frame-rate and quality policy. Kept deterministic for EditMode tests via DescribeProfile.
    /// </summary>
    public sealed class PerformanceManager
    {
        public void Apply(GameSettingsData settings)
        {
            Application.targetFrameRate = TargetFrameRate;
            QualitySettings.vSyncCount = 0;
            QualitySettings.SetQualityLevel(Mathf.Clamp(settings.qualityLevel, 0, 3), true);
        }

        public int TargetFrameRate => SystemInfo.systemMemorySize > 0 && SystemInfo.systemMemorySize < 4096 ? 30 : 60;

        public string DescribeProfile(GameSettingsData settings)
        {
            return TargetFrameRate + " FPS / Quality " + Mathf.Clamp(settings.qualityLevel, 0, 3);
        }
    }
}
