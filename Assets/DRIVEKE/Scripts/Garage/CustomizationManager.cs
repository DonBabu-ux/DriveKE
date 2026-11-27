using System.Collections;
using System.Collections.Generic;
using UnityEngine;
using DRIVEKE.Core;

namespace DRIVEKE.Garage
{
    /// <summary>
    /// Handles vehicle customization: paint, wheels, bumpers, spoilers, mirrors,
    /// decals, number plates, interior trim.
    /// </summary>
    public sealed class CustomizationManager : MonoBehaviour
    {
        [Header("Paint Colors")]
        public Color[] availablePaintColors;
        public Material vehiclePaintMaterial;

        [Header("Wheel Prefabs")]
        public GameObject[] wheelPrefabs;

        [Header("Bumper Prefabs")]
        public GameObject[] frontBumperPrefabs;
        public GameObject[] rearBumperPrefabs;

        [Header("Spoiler Prefabs")]
        public GameObject[] spoilerPrefabs;

        [Header("Mirror Prefabs")]
        public GameObject[] mirrorPrefabs;

        [Header("Decal Textures")]
        public Texture2D[] decalTextures;

        private Dictionary<string, GameObject> customizationSlots = new Dictionary<string, GameObject>();

        private void Awake()
        {
            // Initialize customization slots
            customizationSlots["front_bumper"] = null;
            customizationSlots["rear_bumper"] = null;
            customizationSlots["spoiler"] = null;
            customizationSlots["mirrors"] = null;
            customizationSlots["wheels"] = null;
        }

        /// <summary>
        /// Apply all customization to a vehicle instance.
        /// </summary>
        public void ApplyCustomization(GameObject vehicle, string vehicleId)
        {
            if (vehicle == null) return;

            // Apply saved customization from SaveSystem
            // In a real project, this would load from SaveData
            // For now, apply defaults

            // Apply paint
            Renderer[] renderers = vehicle.GetComponentsInChildren<Renderer>();
            foreach (var renderer in renderers)
            {
                if (renderer.material.name.Contains("VehiclePaint") || renderer.material.name.Contains("Body"))
                {
                    renderer.material.color = Color.white; // default
                }
            }
        }

        /// <summary>
        /// Apply a paint color to the vehicle.
        /// </summary>
        public void ApplyPaint(GameObject vehicle, Color color)
        {
            if (vehicle == null) return;

            Renderer[] renderers = vehicle.GetComponentsInChildren<Renderer>();
            foreach (var renderer in renderers)
            {
                if (renderer.material.name.Contains("VehiclePaint") || renderer.material.name.Contains("Body"))
                {
                    renderer.material.color = color;
                }
            }
        }

        /// <summary>
        /// Swap wheels on the vehicle.
        /// </summary>
        public void SwapWheels(GameObject vehicle, int wheelIndex)
        {
            if (vehicle == null || wheelIndex < 0 || wheelIndex >= wheelPrefabs.Length) return;

            // Find wheel transforms and replace meshes
            // This is a simplified version - real implementation would
            // find wheel objects by name and swap their mesh
            Debug.Log($"Swapping wheels to index {wheelIndex}");
        }

        /// <summary>
        /// Change front bumper.
        /// </summary>
        public void ChangeFrontBumper(GameObject vehicle, int bumperIndex)
        {
            if (vehicle == null) return;
            Debug.Log($"Changing front bumper to index {bumperIndex}");
        }

        /// <summary>
        /// Change rear bumper.
        /// </summary>
        public void ChangeRearBumper(GameObject vehicle, int bumperIndex)
        {
            if (vehicle == null) return;
            Debug.Log($"Changing rear bumper to index {bumperIndex}");
        }

        /// <summary>
        /// Change spoiler.
        /// </summary>
        public void ChangeSpoiler(GameObject vehicle, int spoilerIndex)
        {
            if (vehicle == null) return;
            Debug.Log($"Changing spoiler to index {spoilerIndex}");
        }

        /// <summary>
        /// Change mirrors.
        /// </summary>
        public void ChangeMirrors(GameObject vehicle, int mirrorIndex)
        {
            if (vehicle == null) return;
            Debug.Log($"Changing mirrors to index {mirrorIndex}");
        }

        /// <summary>
        /// Apply a decal to the vehicle.
        /// </summary>
        public void ApplyDecal(GameObject vehicle, int decalIndex)
        {
            if (vehicle == null || decalIndex < 0 || decalIndex >= decalTextures.Length) return;
            Debug.Log($"Applying decal {decalIndex}");
        }

        /// <summary>
        /// Change number plate text.
        /// </summary>
        public void ChangeNumberPlate(GameObject vehicle, string plateText)
        {
            if (vehicle == null) return;
            Debug.Log($"Changing number plate to: {plateText}");
        }

        /// <summary>
        /// Change interior trim.
        /// </summary>
        public void ChangeInteriorTrim(GameObject vehicle, int trimIndex)
        {
            if (vehicle == null) return;
            Debug.Log($"Changing interior trim to index {trimIndex}");
        }
    }
}