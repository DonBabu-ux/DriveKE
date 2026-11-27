using UnityEngine;

namespace DRIVEKE.Vehicle
{
    /// <summary>
    /// ScriptableObject contract for vehicle specifications. Runtime defaults are used until content assets are authored.
    /// </summary>
    [CreateAssetMenu(fileName = "VehicleSpec", menuName = "DRIVE KE/Vehicle Specification")]
    public sealed class VehicleSpecAsset : ScriptableObject
    {
        public string vehicleId;
        public string displayName;
        public string category;
        public long priceKSh;
        public float maxSpeedKmh;
        public float acceleration;
        public float handling;
        public float braking;
        public float massKg;
        public float durability;
        public float fuelCapacityLitres;
        public float fuelEfficiency;
        public string engineSoundId;
        public GameObject exteriorPrefab;
        public GameObject interiorPrefab;
    }
}
