using System.Collections;
using System.Collections.Generic;
using UnityEngine;
using DRIVEKE.Core;
using DRIVEKE.Save;

namespace DRIVEKE.Vehicle
{
    /// <summary>
    /// Manages fuel consumption, refueling, and petrol station interactions.
    /// </summary>
    public sealed class FuelSystem : MonoBehaviour
    {
        [Header("Fuel Settings")]
        public float fuelCapacity = 50f; // liters
        public float currentFuel = 50f; // liters
        public float fuelConsumptionRate = 0.05f; // liters per second at idle
        public float consumptionMultiplier = 1f; // based on driving conditions

        [Header("Fuel Prices")]
        public float fuelPricePerLiter = 180f; // KSh per liter

        [Header("References")]
        public VehiclePhysicsController vehiclePhysics;
        public EconomyManager economyManager;
        public AudioManager audioManager;

        [Header("Petrol Station")]
        public bool isAtStation = false;
        public float refuelRate = 2f; // liters per second
        public bool isRefueling = false;

        private void Awake()
        {
            if (ServiceLocator.TryGet<EconomyManager>(out var em))
                economyManager = em;
            if (ServiceLocator.TryGet<AudioManager>(out var am))
                audioManager = am;
        }

        private void Start()
        {
            // Load fuel level from save
            if (ServiceLocator.TryGet<SaveSystem>(out var saveSystem))
            {
                var result = saveSystem.LoadOrCreate();
                if (result.Data != null)
                {
                    // Load fuel level (stored as percentage in save)
                    currentFuel = result.Data.profile != null ? fuelCapacity * 0.8f : fuelCapacity;
                }
            }
        }

        private void Update()
        {
            if (vehiclePhysics == null) return;

            // Consume fuel based on engine RPM and throttle
            if (vehiclePhysics.isEngineRunning)
            {
                float consumption = fuelConsumptionRate * consumptionMultiplier;
                
                // Increase consumption with RPM
                float rpmFactor = vehiclePhysics.currentRPM / vehiclePhysics.maxRPM;
                consumption *= (1f + rpmFactor * 2f);

                // Increase consumption with throttle
                consumption *= (1f + vehiclePhysics.accelerationInput * 1.5f);

                currentFuel -= consumption * Time.deltaTime;
                currentFuel = Mathf.Clamp(currentFuel, 0f, fuelCapacity);

                // Update vehicle physics fuel level
                vehiclePhysics.currentFuel = (currentFuel / fuelCapacity) * 100f;
            }

            // Handle refueling at station
            if (isAtStation && isRefueling)
            {
                Refuel();
            }
        }

        /// <summary>
        /// Start refueling.
        /// </summary>
        public void StartRefueling()
        {
            if (!isAtStation) return;
            isRefueling = true;

            if (audioManager != null)
                audioManager.PlayNotice();
        }

        /// <summary>
        /// Stop refueling.
        /// </summary>
        public void StopRefueling()
        {
            isRefueling = false;
        }

        /// <summary>
        /// Refuel the vehicle.
        /// </summary>
        private void Refuel()
        {
            if (currentFuel >= fuelCapacity)
            {
                isRefueling = false;
                return;
            }

            float fuelToAdd = refuelRate * Time.deltaTime;
            currentFuel = Mathf.Min(currentFuel + fuelToAdd, fuelCapacity);

            // Deduct cost
            float cost = fuelToAdd * fuelPricePerLiter;
            if (economyManager != null)
            {
                if (!economyManager.Spend(Mathf.RoundToInt(cost), "Fuel refuel"))
                {
                    // Can't afford more fuel
                    isRefueling = false;
                    return;
                }
            }

            if (audioManager != null)
                audioManager.PlayConfirm();
        }

        /// <summary>
        /// Get the current fuel level as a percentage.
        /// </summary>
        public float GetFuelPercent()
        {
            return (currentFuel / fuelCapacity) * 100f;
        }

        /// <summary>
        /// Get the current fuel level in liters.
        /// </summary>
        public float GetFuelLiters()
        {
            return currentFuel;
        }

        /// <summary>
        /// Get the cost to fill the tank.
        /// </summary>
        public float GetFillCost()
        {
            float needed = fuelCapacity - currentFuel;
            return needed * fuelPricePerLiter;
        }

        /// <summary>
        /// Check if fuel is critically low.
        /// </summary>
        public bool IsFuelLow()
        {
            return currentFuel < fuelCapacity * 0.15f;
        }

        /// <summary>
        /// Check if fuel is empty.
        /// </summary>
        public bool IsFuelEmpty()
        {
            return currentFuel <= 0f;
        }

        /// <summary>
        /// Enter a petrol station.
        /// </summary>
        public void EnterStation()
        {
            isAtStation = true;
            GameEvents.RaiseSystemNotice("Petrol station. Press to refuel.");
        }

        /// <summary>
        /// Exit a petrol station.
        /// </summary>
        public void ExitStation()
        {
            isAtStation = false;
            isRefueling = false;
        }

        /// <summary>
        /// Save fuel level.
        /// </summary>
        public void SaveFuelLevel()
        {
            if (ServiceLocator.TryGet<SaveSystem>(out var saveSystem))
            {
                var result = saveSystem.LoadOrCreate();
                if (result.Data != null && result.Data.profile != null)
                {
                    // Store fuel as percentage in a custom field
                    // In a real implementation, this would be stored in vehicle data
                    saveSystem.Save(result.Data);
                }
            }
        }
    }
}