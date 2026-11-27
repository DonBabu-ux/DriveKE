using System.Collections;
using System.Collections.Generic;
using UnityEngine;
using DRIVEKE.Core;

namespace DRIVEKE.Vehicle
{
    /// <summary>
    /// ScriptableObject defining a vehicle's specifications.
    /// </summary>
    [CreateAssetMenu(fileName = "VehicleSpec", menuName = "DRIVE KE/Vehicle Specification")]
    public class VehicleSpec : ScriptableObject
    {
        [Header("Identity")]
        public string vehicleId;
        public string vehicleName;
        public string category;
        public string description;

        [Header("Pricing")]
        public long priceKSh;
        public bool isPurchasable = true;

        [Header("Performance")]
        public float maxSpeedKmh = 150f;
        public float acceleration = 8f;
        public float handling = 7f;
        public float braking = 8f;
        public float mass = 1200f;
        public float durability = 80f;

        [Header("Fuel")]
        public float fuelCapacity = 50f;
        public float fuelEfficiency = 12f; // km per liter

        [Header("Engine")]
        public float maxEngineTorque = 400f;
        public float maxRPM = 6000f;
        public float idleRPM = 800f;
        public AnimationCurve torqueCurve = AnimationCurve.Linear(0f, 0f, 1f, 1f);

        [Header("Transmission")]
        public float[] gearRatios = { 3.5f, 2.5f, 1.8f, 1.3f, 1.0f, 0.8f };
        public float reverseGearRatio = -3.5f;
        public float finalDriveRatio = 3.5f;
        public bool automaticTransmission = true;

        [Header("Steering")]
        public float maxSteeringAngle = 35f;
        public float steeringSpeed = 5f;

        [Header("Braking")]
        public float maxBrakeTorque = 300f;
        public float brakeBalance = 0.6f;
        public float handbrakeTorque = 1000f;

        [Header("Suspension")]
        public float suspensionSpring = 35000f;
        public float suspensionDamper = 4500f;
        public float suspensionTargetPosition = 0.5f;
        public float antiRollBar = 5000f;

        [Header("Tires")]
        public float tireFriction = 1f;
        public float tireGrip = 1f;

        [Header("Aerodynamics")]
        public float dragCoefficient = 0.3f;
        public float frontalArea = 2.2f;
        public float downforce = 50f;

        [Header("Visual")]
        public GameObject exteriorPrefab;
        public GameObject interiorPrefab;
        public GameObject wheelPrefab;
        public Material bodyMaterial;
        public Color defaultColor = Color.white;

        [Header("Audio")]
        public AudioClip engineIdleClip;
        public AudioClip engineRevClip;
        public AudioClip hornClip;

        [Header("Unlock")]
        public int unlockLevel = 1;
        public bool isStarterVehicle = false;

        /// <summary>
        /// Get a formatted spec string.
        /// </summary>
        public string GetSpecString()
        {
            return $"Max Speed: {maxSpeedKmh} km/h\n" +
                   $"Acceleration: {acceleration:F1}\n" +
                   $"Handling: {handling:F1}\n" +
                   $"Braking: {braking:F1}\n" +
                   $"Weight: {mass} kg\n" +
                   $"Fuel Capacity: {fuelCapacity} L\n" +
                   $"Efficiency: {fuelEfficiency} km/L\n" +
                   $"Durability: {durability:F0}%";
        }
    }
}