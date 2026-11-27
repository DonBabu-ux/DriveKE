using System.Collections.Generic;

namespace DRIVEKE.Core
{
    public sealed class BootStep
    {
        public readonly string Key;
        public readonly string Label;

        public BootStep(string key, string label)
        {
            Key = key;
            Label = label;
        }
    }

    /// <summary>
    /// Data-only boot order. Kept separate from MonoBehaviours so EditMode tests can assert the sequence.
    /// </summary>
    public static class BootSequenceDefinition
    {
        public static readonly string TargetScene = "02_MainMenu";

        public static IReadOnlyList<BootStep> Steps
        {
            get
            {
                return new[]
                {
                    new BootStep("save_integrity", "Checking save integrity"),
                    new BootStep("load_profile", "Loading driver profile"),
                    new BootStep("restore_settings", "Restoring settings"),
                    new BootStep("load_owned_vehicles", "Loading owned vehicles"),
                    new BootStep("init_audio", "Initializing audio channels"),
                    new BootStep("init_services", "Starting game services"),
                    new BootStep("transition", "Opening main menu")
                };
            }
        }
    }
}
