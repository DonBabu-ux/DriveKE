using System.Collections;
using System.Collections.Generic;
using UnityEngine;
using DRIVEKE.Core;

namespace DRIVEKE.Vehicle
{
    /// <summary>
    /// Handles the core vehicle physics using Unity WheelColliders.
    /// Attach to the player vehicle prefab.
    /// </summary>
    public sealed class VehiclePhysicsController : MonoBehaviour
    {
        [Header("Wheel Settings")]
        public WheelCollider frontLeftCollider;
        public WheelCollider frontRightCollider;
        public WheelCollider rearLeftCollider;
        public WheelCollider rearRightCollider;

        public Transform frontLeftTransform;
        public Transform frontRightTransform;
        public Transform rearLeftTransform;
        public Transform rearRightTransform;

        [Header("Physics Parameters")]
        public float maxEngineTorque = 400f;
        public float currentEngineTorque;
        public float brakeTorque = 300f;
        public float steeringAngle = 0f;
        public float maxSteeringAngle = 35f;
        public float gearRatio = 1.5f;
        public float currentGear = 1f;
        public float maxRPM = 6000f;
        public float currentRPM;
        public float idleRPM = 800f;
        public float dragCoefficient = 0.3f;
        public float frontalArea = 2.2f;
        public float airDensity = 1.225f;

        [Header("Performance")]
        public float mass = 1500f;
        public float dragForce;
        public float liftForce;
        public float fuelConsumptionRate = 0.05f;
        public float currentFuel = 50f; // percentage 0-100
        public float fuelCapacity = 50f;

        [Header("Handling")]
        public float brakeBalance = 0.5f;
        public float handbrakeTorque = 1000f;
        public bool isHandbrakeEngaged = false;

        private Rigidbody rb;
        private float targetSteering = 0f;
        private float accelerationInput = 0f;
        private float brakeInput = 0f;
        private float gearInput = 0f;
        private bool isEngineRunning = true;

        private void Awake()
        {
            rb = GetComponent<Rigidbody>();
            rb.mass = mass;
            rb.freezeRotation = true;
        }

        private void FixedUpdate()
        {
            if (!isEngineRunning) return;

            UpdateRPM();
            ApplyDrag();
            HandleInput();
            ApplySteering();
            ApplyTorque();
            ApplyBrakes();
            UpdateWheels();
        }

        private void UpdateRPM()
        {
            float wheelSpeed = 0f;
            foreach (var col in new WheelCollider[] { frontLeftCollider, frontRightCollider, rearLeftCollider, rearRightCollider })
            {
                wheelSpeed += col.rpm;
            }
            wheelSpeed /= 4f;

            currentRPM = wheelSpeed * gearRatio;
            // Convert RPM to speed for display
            // Rough conversion: at 1st gear, ~100 RPM ≈ 1 km/h (varies by vehicle)
            // We'll calculate speed separately

            // Fuel consumption based on RPM and throttle
            if (accelerationInput > 0.1f)
            {
                currentFuel -= fuelConsumptionRate * accelerationInput * (currentRPM / maxRPM) * Time.fixedDeltaTime;
                currentFuel = Mathf.Clamp01(currentFuel);
            }
        }

        private void ApplyDrag()
        {
            // Simple aerodynamic drag
            Vector3 velocity = rb.velocity;
            float speed = velocity.magnitude;
            dragForce = 0.5f * airDensity * dragCoefficient * frontalArea * speed * speed;
            Vector3 dragVector = -velocity.normalized * dragForce;
            rb.AddForce(dragVector, ForceMode.Acceleration);
        }

        private void HandleInput()
        {
            // These would normally come from VehicleInputController
            // For now, use simple input axes
            accelerationInput = Input.GetAxis("Gas");
            brakeInput = Input.GetAxis("Brake");
            gearInput = Input.GetAxis("Gear");
            targetSteering = Input.GetAxis("Steering") * maxSteeringAngle;
        }

        private void ApplySteering()
        {
            // Apply steering to front wheels
            float steering = Mathf.Lerp(steeringAngle, targetSteering, 0.1f);
            frontLeftCollider.steerAngle = steering;
            frontRightCollider.steerAngle = steering;
            steeringAngle = steering;

            // Visual update of wheel transforms would go here
        }

        private void ApplyTorque()
        {
            // Apply engine torque to all wheels based on current gear
            float torqueMultiplier = currentGear / 1f; // simplified
            float torque = currentEngineTorque * torqueMultiplier * accelerationInput;

            foreach (var col in new WheelCollider[] { frontLeftCollider, frontRightCollider, rearLeftCollider, rearRightCollider })
            {
                col.motorTorque = torque;
            }
        }

        private void ApplyBrakes()
        {
            // Apply brake torque based on input and brake balance
            float frontBrake = brakeTorque * brakeBalance * brakeInput;
            float rearBrake = brakeTorque * (1f - brakeBalance) * brakeInput;

            frontLeftCollider.brakeTorque = frontBrake;
            frontRightCollider.brakeTorque = frontBrake;
            rearLeftCollider.brakeTorque = rearBrake;
            rearRightCollider.brakeTorque = rearBrake;

            // Activate brake lights when braking
            // (would be handled by an animator or UI system)
        }

        private void UpdateWheels()
        {
            // Update visual wheel transforms
            WheelCollider[] colliders = new WheelCollider[] { frontLeftCollider, frontRightCollider, rearLeftCollider, rearRightCollider };
            Transform[] transforms = new Transform[] { frontLeftTransform, frontRightTransform, rearLeftTransform, rearRightTransform };

            for (int i = 0; i < colliders.Length; i++)
            {
                Vector3 position;
                Quaternion rotation;
                colliders[i].GetWorldPose(out position, out rotation);

                if (transforms[i] != null)
                {
                    transforms[i].position = position;
                    transforms[i].rotation = rotation;
                }
            }
        }

        // Public methods for gear shifting and handbrake
        public void ShiftGear(float direction)
        {
            // Simple gear shifting
            currentGear = Mathf.Clamp(currentGear + direction, 1f, 5f);
        }

        public void ToggleHandbrake()
        {
            isHandbrakeEngaged = !isHandbrakeEngaged;
            // Apply handbrake torque to all wheels
            foreach (var col in new WheelCollider[] { frontLeftCollider, frontRightCollider, rearLeftCollider, rearRightCollider })
            {
                if (isHandbrakeEngaged)
                    col.brakeTorque = handbrakeTorque;
                else
                    col.brakeTorque = 0f;
            }
        }

        public float GetCurrentSpeedKmh()
        {
            // Calculate speed from RPM and gear
            if (currentRPM > 0 && currentGear > 0)
            {
                // Rough conversion - actual depends on gear ratio, tire size, etc.
                return (currentRPM / (maxRPM / 100f)) * currentGear * 1.5f;
            }
            return 0f;
        }

        public float GetFuelLevelPercent()
        {
            return currentFuel * 100f;
        }

        public void EngineStart(bool start)
        {
            isEngineRunning = start;
            if (start)
            {
                currentRPM = idleRPM;
                currentFuel = Mathf.Clamp01(currentFuel + 2f); // small top-up on start
            }
        }
    }
}