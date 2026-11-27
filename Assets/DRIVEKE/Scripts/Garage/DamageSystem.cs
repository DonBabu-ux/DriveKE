using System.Collections;
using System.Collections.Generic;
using UnityEngine;
using DRIVEKE.Core;

namespace DRIVEKE.Garage
{
    /// <summary>
    /// Handles vehicle damage tracking, repair cost calculation, and repair execution.
    /// </summary>
    public sealed class DamageSystem : MonoBehaviour
    {
        [Header("Damage Parameters")]
        public float baseRepairCostPerPercent = 50f; // KSh per 1% damage
        public float minRepairCost = 100f;
        public float maxRepairCost = 50000f;

        [Header("Damage Multipliers")]
        public float collisionSpeedMultiplier = 1.5f;
        public float impactDirectionMultiplier = 1.2f;
        public float objectWeightMultiplier = 1.0f;

        private Dictionary<string, float> vehicleConditions = new Dictionary<string, float>();

        private void Awake()
        {
            // Initialize default conditions
        }

        /// <summary>
        /// Get the current condition (0-100%) of a vehicle.
        /// </summary>
        public float GetCondition(string vehicleId)
        {
            if (vehicleConditions.TryGetValue(vehicleId, out float condition))
            {
                return condition;
            }
            return 100f; // default
        }

        /// <summary>
        /// Set the condition of a vehicle.
        /// </summary>
        public void SetCondition(string vehicleId, float condition)
        {
            vehicleConditions[vehicleId] = Mathf.Clamp(condition, 0f, 100f);
        }

        /// <summary>
        /// Apply damage to a vehicle based on collision parameters.
        /// </summary>
        public void ApplyDamage(string vehicleId, float collisionSpeed, Vector3 impactDirection, float objectWeight)
        {
            float damage = collisionSpeed * collisionSpeedMultiplier;
            damage *= impactDirectionMultiplier;
            damage *= objectWeightMultiplier;

            // Convert damage to condition reduction (0-100 scale)
            float conditionReduction = damage * 0.1f;
            float currentCondition = GetCondition(vehicleId);
            float newCondition = Mathf.Max(0f, currentCondition - conditionReduction);

            SetCondition(vehicleId, newCondition);

            GameEvents.RaiseSystemNotice($"Vehicle damaged: {newCondition:F0}% condition remaining");
        }

        /// <summary>
        /// Calculate the repair cost for a vehicle based on its current damage.
        /// </summary>
        public float CalculateRepairCost(string vehicleId)
        {
            float condition = GetCondition(vehicleId);
            float damagePercent = 100f - condition;

            if (damagePercent <= 0f)
                return 0f;

            float cost = damagePercent * baseRepairCostPerPercent;
            cost = Mathf.Clamp(cost, minRepairCost, maxRepairCost);

            return cost;
        }

        /// <summary>
        /// Repair a vehicle to 100% condition.
        /// </summary>
        public void RepairVehicle(string vehicleId)
        {
            SetCondition(vehicleId, 100f);
            GameEvents.RaiseSystemNotice("Vehicle repaired to 100%");
        }

        /// <summary>
        /// Get the damage level description.
        /// </summary>
        public string GetDamageDescription(float condition)
        {
            if (condition >= 90f) return "Excellent";
            if (condition >= 70f) return "Good";
            if (condition >= 50f) return "Fair";
            if (condition >= 30f) return "Poor";
            if (condition >= 10f) return "Critical";
            return "Destroyed";
        }
    }
}