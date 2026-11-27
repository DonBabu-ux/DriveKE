using System;
using System.Collections.Generic;
using DRIVEKE.Core;
using DRIVEKE.Profile;
using DRIVEKE.Save;

namespace DRIVEKE.Vehicle
{
    [Serializable]
    public sealed class VehicleSpec
    {
        public string Id;
        public string Name;
        public string Category;
        public long PriceKSh;
        public float MaxSpeedKmh;
        public float Acceleration;
        public float Handling;
        public float Braking;
        public float MassKg;
        public float Durability;
        public float FuelCapacityLitres;
        public float FuelEfficiency;
        public string EngineSoundId;

        public VehicleSpec(
            string id, string name, string category, long priceKSh,
            float maxSpeedKmh, float acceleration, float handling, float braking,
            float massKg, float durability, float fuelCapacityLitres,
            float fuelEfficiency, string engineSoundId)
        {
            Id = id;
            Name = name;
            Category = category;
            PriceKSh = priceKSh;
            MaxSpeedKmh = maxSpeedKmh;
            Acceleration = acceleration;
            Handling = handling;
            Braking = braking;
            MassKg = massKg;
            Durability = durability;
            FuelCapacityLitres = fuelCapacityLitres;
            FuelEfficiency = fuelEfficiency;
            EngineSoundId = engineSoundId;
        }
    }

    /// <summary>
    /// Ownership, selection, and purchase validation. Prices and specs are taken from the production brief.
    /// </summary>
    public sealed class VehicleManager
    {
        public const string StarterVehicleId = "mamba_100";

        private readonly SaveData _saveData;
        private readonly PlayerProfileManager _profile;
        private readonly Dictionary<string, VehicleSpec> _catalog;

        public VehicleManager(SaveData saveData, PlayerProfileManager profile)
        {
            _saveData = saveData ?? throw new ArgumentNullException(nameof(saveData));
            _profile = profile ?? throw new ArgumentNullException(nameof(profile));
            _catalog = BuildCatalog();
        }

        public IReadOnlyList<string> OwnedVehicleIds => _saveData.ownedVehicleIds;
        public int OwnedCount => _saveData.ownedVehicleIds.Count;
        public string SelectedVehicleId => _saveData.profile.selectedVehicleId;

        public static Dictionary<string, VehicleSpec> BuildCatalog()
        {
            return new Dictionary<string, VehicleSpec>(StringComparer.Ordinal)
            {
                { "mamba_100", new VehicleSpec("mamba_100", "MAMBA 100", "Compact hatchback", 0, 145, 7.4f, 7.2f, 8.4f, 1080, 70, 38, 17.5f, "engine_compact") },
                { "mamba_sedan", new VehicleSpec("mamba_sedan", "MAMBA SEDAN", "Sedan", 180000, 178, 8.6f, 7.8f, 9.1f, 1320, 78, 52, 14.2f, "engine_sedan") },
                { "mamba_sport", new VehicleSpec("mamba_sport", "MAMBA SPORT", "Sports sedan", 450000, 224, 12.8f, 9.4f, 10.8f, 1460, 74, 58, 10.6f, "engine_sport") },
                { "safari_suv", new VehicleSpec("safari_suv", "SAFARI SUV", "SUV", 850000, 192, 9.2f, 6.9f, 9.6f, 1930, 92, 78, 8.9f, "engine_suv") },
                { "executive", new VehicleSpec("executive", "EXECUTIVE", "Luxury sedan", 1500000, 238, 11.4f, 8.8f, 11.2f, 1810, 88, 66, 9.4f, "engine_luxury") }
            };
        }

        public static VehicleSpec GetSpec(string vehicleId)
        {
            VehicleSpec spec;
            return BuildCatalog().TryGetValue(vehicleId, out spec) ? spec : null;
        }

        public VehicleSpec GetOwnedSpec(string vehicleId)
        {
            if (!_saveData.ownedVehicleIds.Contains(vehicleId))
            {
                return null;
            }

            VehicleSpec spec;
            return _catalog.TryGetValue(vehicleId, out spec) ? spec : null;
        }

        public VehicleSpec GetSelectedSpec()
        {
            return GetOwnedSpec(SelectedVehicleId);
        }

        public void EnsureStarterOwned()
        {
            if (!_saveData.ownedVehicleIds.Contains(StarterVehicleId))
            {
                _saveData.ownedVehicleIds.Add(StarterVehicleId);
            }

            if (!_saveData.ownedVehicleIds.Contains(_saveData.profile.selectedVehicleId))
            {
                _saveData.profile.selectedVehicleId = StarterVehicleId;
            }
        }

        public bool IsOwned(string vehicleId)
        {
            return _saveData.ownedVehicleIds.Contains(vehicleId);
        }

        public bool CanPurchase(string vehicleId)
        {
            VehicleSpec spec;
            return _catalog.TryGetValue(vehicleId, out spec) && !IsOwned(vehicleId) && _profile.CanAfford(spec.PriceKSh);
        }

        public bool Purchase(string vehicleId)
        {
            if (!CanPurchase(vehicleId))
            {
                return false;
            }

            VehicleSpec spec = _catalog[vehicleId];
            if (!_profile.Spend(spec.PriceKSh, "Vehicle purchase: " + spec.Name))
            {
                return false;
            }

            _saveData.ownedVehicleIds.Add(vehicleId);
            SelectVehicle(vehicleId);
            GameEvents.RaiseSystemNotice(spec.Name + " added to garage");
            return true;
        }

        public bool SelectVehicle(string vehicleId)
        {
            if (!IsOwned(vehicleId))
            {
                return false;
            }

            _profile.SelectVehicle(vehicleId);
            return true;
        }
    }
}
