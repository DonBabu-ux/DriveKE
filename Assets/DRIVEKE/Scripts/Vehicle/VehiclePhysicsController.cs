using System.Collections;
using System.Collections.Generic;
using UnityEngine;
using DRIVEKE.Core;

namespace DRIVEKE.Vehicle
{
    /// <summary>
    /// Complete vehicle physics controller using WheelColliders.
    /// Handles: torque, braking, steering, suspension, body roll, gears, RPM, fuel, damage.
    /// </summary>
    public sealed class VehiclePhysicsController : MonoBehaviour
    {
        [Header("Wheel Colliders")]
        public WheelCollider frontLeftCollider;
        public WheelCollider frontRightCollider;
        public WheelCollider rearLeftCollider;
        public WheelCollider rearRightCollider;

        [Header("Wheel Transforms")]
        public Transform frontLeftTransform;
        public Transform frontRightTransform;
        public Transform rearLeftTransform;
        public Transform rearRightTransform;

        [Header("Engine")]
        public float maxEngineTorque = 400f;
        public float maxRPM = 6000f;
        public float idleRPM = 800f;
        public float engineBrakeTorque = 50f;
        public AnimationCurve torqueCurve = AnimationCurve.Linear(0f, 0f, 1f, 1f);

        [Header("Transmission")]
        public float[] gearRatios = { 3.5f, 2.5f, 1.8f, 1.3f, 1.0f, 0.8f };
        public float reverseGearRatio = -3.5f;
        public float finalDriveRatio = 3.5f;
        public float shiftUpRPM = 5500f;
        public float shiftDownRPM = 2000f;
        public bool automaticTransmission = true;

        [Header("Steering")]
        public float maxSteeringAngle = 35f;
        public float steeringSpeed = 5f;
        public float returnSpeed = 3f;
        public float steeringDamping = 0.1f;

        [Header("Braking")]
        public float maxBrakeTorque = 300f;
        public float brakeBalance = 0.6f; // front brake bias
        public float handbrakeTorque = 1000f;

        [Header("Suspension")]
        public float suspensionSpring = 35000f;
        public float suspensionDamper = 4500f;
        public float suspensionTargetPosition = 0.5f;
        public float antiRollBar = 5000f;

        [Header("Tires")]
        public float tireFriction = 1f;
        public float tireGrip = 1f;
        public float tireWear = 0f;
        public float maxTireWear = 100f;

        [Header("Aerodynamics")]
        public float dragCoefficient = 0.3f;
        public float frontalArea = 2.2f;
        public float airDensity = 1.225f;
        public float downforce = 50f;

        [Header("Mass")]
        public float mass = 1500f;
        public Vector3 centerOfMass = new Vector3(0f, 0.2f, 0f);

        [Header("Fuel")]
        public float fuelCapacity = 50f;
        public float currentFuel = 50f;
        public float fuelConsumptionRate = 0.05f;

        [Header("Damage")]
        public float currentCondition = 100f;
        public float damageThreshold = 10f;

        // State
        private Rigidbody rb;
        private float currentEngineTorque = 0f;
        private float currentSteering = 0f;
        private float targetSteering = 0f;
        private float currentRPM = 0f;
        private int currentGear = 1; // 1-6, 0 = reverse, -1 = neutral
        private float gearRatio = 1f;
        private float throttleInput = 0f;
        private float brakeInput = 0f;
        private bool isHandbrakeEngaged = false;
        private bool isEngineRunning = true;
        private float speedKmh = 0f;

        // Wheel data
        private WheelHit[] wheelHits = new WheelHit[4];
        private float[] wheelRPMs = new float[4];

        private void Awake()
        {
            rb = GetComponent<Rigidbody>();
            rb.mass = mass;
            rb.centerOfMass = centerOfMass;
            rb.freezeRotation = true;

            // Configure wheel colliders
            ConfigureWheelColliders();
        }

        private void ConfigureWheelColliders()
        {
            WheelCollider[] colliders = { frontLeftCollider, frontRightCollider, rearLeftCollider, rearRightCollider };
            foreach (var col in colliders)
            {
                if (col == null) continue;

                // Suspension
                JointSpring spring = col.suspensionSpring;
                spring.spring = suspensionSpring;
                spring.damper = suspensionDamper;
                spring.targetPosition = suspensionTargetPosition;
                col.suspensionSpring = spring;

                // Forward friction
                WheelFrictionCurve forwardFriction = col.forwardFriction;
                forwardFriction.extremumSlip = 0.4f;
                forwardFriction.extremumValue = 1f;
                forwardFriction.asymptoteSlip = 0.8f;
                forwardFriction.asymptoteValue = 0.5f;
                forwardFriction.stiffness = tireFriction * tireGrip;
                col.forwardFriction = forwardFriction;

                // Sideways friction
                WheelFrictionCurve sidewaysFriction = col.sidewaysFriction;
                sidewaysFriction.extremumSlip = 0.2f;
                sidewaysFriction.extremumValue = 1f;
                sidewaysFriction.asymptoteSlip = 0.5f;
                sidewaysFriction.asymptoteValue = 0.75f;
                sidewaysFriction.stiffness = tireFriction * tireGrip;
                col.sidewaysFriction = sidewaysFriction;
            }
        }

        private void FixedUpdate()
        {
            if (!isEngineRunning) return;

            // Get inputs
            GetInputs();

            // Calculate speed
            speedKmh = rb.velocity.magnitude * 3.6f;

            // Update RPM
            UpdateRPM();

            // Apply aerodynamics
            ApplyAerodynamics();

            // Apply anti-roll bar
            ApplyAntiRollBar();

            // Apply steering
            ApplySteering();

            // Apply torque
            ApplyTorque();

            // Apply brakes
            ApplyBrakes();

            // Update wheels
            UpdateWheels();

            // Consume fuel
            ConsumeFuel();

            // Auto-shift (if automatic)
            if (automaticTransmission)
            {
                AutoShift();
            }
        }

        private void GetInputs()
        {
            // These would normally come from VehicleInputController
            // For now, use Unity input axes
            throttleInput = Input.GetAxis("Vertical");
            brakeInput = Input.GetAxis("Brake");
            targetSteering = Input.GetAxis("Horizontal") * maxSteeringAngle;
        }

        private void UpdateRPM()
        {
            // Calculate average wheel RPM
            float wheelRPM = 0f;
            WheelCollider[] colliders = { frontLeftCollider, frontRightCollider, rearLeftCollider, rearRightCollider };
            for (int i = 0; i < colliders.Length; i++)
            {
                if (colliders[i] != null)
                {
                    colliders[i].GetGroundHit(out wheelHits[i]);
                    wheelRPMs[i] = colliders[i].rpm;
                    wheelRPM += wheelRPMs[i];
                }
            }
            wheelRPM /= 4f;

            // Calculate engine RPM from wheel RPM and gear ratio
            if (currentGear == 0) // neutral
            {
                currentRPM = Mathf.Lerp(currentRPM, idleRPM, 0.1f);
            }
            else if (currentGear == -1) // reverse
            {
                currentRPM = Mathf.Abs(wheelRPM) * Mathf.Abs(reverseGearRatio) * finalDriveRatio;
            }
            else
            {
                gearRatio = gearRatios[currentGear - 1];
                currentRPM = Mathf.Abs(wheelRPM) * gearRatio * finalDriveRatio;
            }

            // Clamp RPM
            currentRPM = Mathf.Clamp(currentRPM, idleRPM, maxRPM);

            // Add throttle response
            if (throttleInput > 0.1f)
            {
                currentRPM = Mathf.Lerp(currentRPM, maxRPM * throttleInput, 0.05f);
            }
        }

        private void ApplyAerodynamics()
        {
            // Drag force
            Vector3 velocity = rb.velocity;
            float speed = velocity.magnitude;
            float dragForce = 0.5f * airDensity * dragCoefficient * frontalArea * speed * speed;
            Vector3 dragVector = -velocity.normalized * dragForce;
            rb.AddForce(dragVector, ForceMode.Acceleration);

            // Downforce
            rb.AddForce(-transform.up * downforce * speed * speed * 0.01f, ForceMode.Acceleration);
        }

        private void ApplyAntiRollBar()
        {
            // Anti-roll bar for body roll reduction
            WheelHit hitLeft, hitRight;
            bool groundedLeft = frontLeftCollider.GetGroundHit(out hitLeft);
            bool groundedRight = frontRightCollider.GetGroundHit(out hitRight);

            if (groundedLeft && groundedRight)
            {
                float travelLeft = 1f - (hitLeft.distance / frontLeftCollider.suspensionDistance);
                float travelRight = 1f - (hitRight.distance / frontRightCollider.suspensionDistance);
                float antiRollForce = (travelLeft - travelRight) * antiRollBar;

                rb.AddForceAtPosition(transform.up * antiRollForce, frontLeftCollider.transform.position);
                rb.AddForceAtPosition(-transform.up * antiRollForce, frontRightCollider.transform.position);
            }
        }

        private void ApplySteering()
        {
            // Smooth steering
            currentSteering = Mathf.Lerp(currentSteering, targetSteering, steeringSpeed * Time.fixedDeltaTime);

            // Apply to front wheels
            frontLeftCollider.steerAngle = currentSteering;
            frontRightCollider.steerAngle = currentSteering;

            // Steering damping at high speeds
            if (speedKmh > 50f)
            {
                float dampingFactor = 1f - (speedKmh - 50f) / 100f;
                dampingFactor = Mathf.Clamp01(dampingFactor);
                frontLeftCollider.steerAngle *= dampingFactor;
                frontRightCollider.steerAngle *= dampingFactor;
            }
        }

        private void ApplyTorque()
        {
            // Calculate engine torque from RPM
            float normalizedRPM = Mathf.Clamp01(currentRPM / maxRPM);
            float torqueMultiplier = torqueCurve.Evaluate(normalizedRPM);
            currentEngineTorque = maxEngineTorque * torqueMultiplier * throttleInput;

            // Apply torque to all wheels
            float torque = currentEngineTorque;

            // In reverse, apply to rear wheels only
            if (currentGear == -1)
            {
                rearLeftCollider.motorTorque = torque * reverseGearRatio;
                rearRightCollider.motorTorque = torque * reverseGearRatio;
                frontLeftCollider.motorTorque = 0f;
                frontRightCollider.motorTorque = 0f;
            }
            else if (currentGear == 0) // neutral
            {
                // No torque
                frontLeftCollider.motorTorque = 0f;
                frontRightCollider.motorTorque = 0f;
                rearLeftCollider.motorTorque = 0f;
                rearRightCollider.motorTorque = 0f;
            }
            else
            {
                // Apply torque to all wheels (4WD)
                frontLeftCollider.motorTorque = torque;
                frontRightCollider.motorTorque = torque;
                rearLeftCollider.motorTorque = torque;
                rearRightCollider.motorTorque = torque;
            }
        }

        private void ApplyBrakes()
        {
            float frontBrake = maxBrakeTorque * brakeBalance * brakeInput;
            float rearBrake = maxBrakeTorque * (1f - brakeBalance) * brakeInput;

            if (isHandbrakeEngaged)
            {
                rearLeftCollider.brakeTorque = handbrakeTorque;
                rearRightCollider.brakeTorque = handbrakeTorque;
                frontLeftCollider.brakeTorque = 0f;
                frontRightCollider.brakeTorque = 0f;
            }
            else
            {
                frontLeftCollider.brakeTorque = frontBrake;
                frontRightCollider.brakeTorque = frontBrake;
                rearLeftCollider.brakeTorque = rearBrake;
                rearRightCollider.brakeTorque = rearBrake;
            }

            // Engine braking
            if (throttleInput < 0.1f && brakeInput < 0.1f)
            {
                frontLeftCollider.brakeTorque += engineBrakeTorque;
                frontRightCollider.brakeTorque += engineBrakeTorque;
                rearLeftCollider.brakeTorque += engineBrakeTorque;
                rearRightCollider.brakeTorque += engineBrakeTorque;
            }
        }

        private void UpdateWheels()
        {
            WheelCollider[] colliders = { frontLeftCollider, frontRightCollider, rearLeftCollider, rearRightCollider };
            Transform[] transforms = { frontLeftTransform, frontRightTransform, rearLeftTransform, rearRightTransform };

            for (int i = 0; i < colliders.Length; i++)
            {
                if (colliders[i] == null || transforms[i] == null) continue;

                Vector3 position;
                Quaternion rotation;
                colliders[i].GetWorldPose(out position, out rotation);

                transforms[i].position = position;
                transforms[i].rotation = rotation;
            }
        }

        private void ConsumeFuel()
        {
            if (throttleInput > 0.1f)
            {
                float consumption = fuelConsumptionRate * throttleInput * (currentRPM / maxRPM) * Time.fixedDeltaTime;
                currentFuel -= consumption;
                currentFuel = Mathf.Clamp(currentFuel, 0f, fuelCapacity);

                // Update fuel system if attached
                if (ServiceLocator.TryGet<FuelSystem>(out var fuel))
                {
                    fuel.currentFuel = currentFuel;
                }
            }
        }

        private void AutoShift()
        {
            if (currentGear <= 0) return; // Don't auto-shift in reverse/neutral

            if (currentRPM > shiftUpRPM && currentGear < gearRatios.Length)
            {
                ShiftUp();
            }
            else if (currentRPM < shiftDownRPM && currentGear > 1)
            {
                ShiftDown();
            }
        }

        // === PUBLIC METHODS ===

        public void ShiftUp()
        {
            if (currentGear < gearRatios.Length)
            {
                currentGear++;
                if (ServiceLocator.TryGet<AudioManager>(out var audio))
                    audio.PlayGearShift();
            }
        }

        public void ShiftDown()
        {
            if (currentGear > 1)
            {
                currentGear--;
                if (ServiceLocator.TryGet<AudioManager>(out var audio))
                    audio.PlayGearShift();
            }
        }

        public void SetGear(int gear)
        {
            currentGear = Mathf.Clamp(gear, -1, gearRatios.Length);
        }

        public void ToggleHandbrake()
        {
            isHandbrakeEngaged = !isHandbrakeEngaged;
        }

        public void EngineStart(bool start)
        {
            isEngineRunning = start;
            if (start)
            {
                currentRPM = idleRPM;
                if (ServiceLocator.TryGet<AudioManager>(out var audio))
                    audio.StartEngine();
            }
            else
            {
                if (ServiceLocator.TryGet<AudioManager>(out var audio))
                    audio.StopEngine();
            }
        }

        public float GetCurrentSpeedKmh()
        {
            return speedKmh;
        }

        public float GetCurrentRPM()
        {
            return currentRPM;
        }

        public int GetCurrentGear()
        {
            return currentGear;
        }

        public float GetFuelLevel()
        {
            return (currentFuel / fuelCapacity) * 100f;
        }

        public float GetCondition()
        {
            return currentCondition;
        }

        public void ApplyDamage(float damage)
        {
            currentCondition -= damage;
            currentCondition = Mathf.Clamp(currentCondition, 0f, 100f);

            // Reduce performance based on damage
            if (currentCondition < 50f)
            {
                maxEngineTorque *= 0.8f;
                tireFriction *= 0.9f;
            }

            if (currentCondition < 20f)
            {
                maxEngineTorque *= 0.5f;
                tireFriction *= 0.7f;
            }
        }

        // Input setters (called by VehicleInputController)
        public void SetThrottle(float value)
        {
            throttleInput = Mathf.Clamp01(value);
        }

        public void SetBrake(float value)
        {
            brakeInput = Mathf.Clamp01(value);
        }

        public void SetSteering(float value)
        {
            targetSteering = Mathf.Clamp(value, -maxSteeringAngle, maxSteeringAngle);
        }

        private void OnCollisionEnter(Collision collision)
        {
            // Calculate damage based on collision speed
            float collisionSpeed = collision.relativeVelocity.magnitude;
            if (collisionSpeed > damageThreshold)
            {
                float damage = collisionSpeed * 0.5f;
                ApplyDamage(damage);

                if (ServiceLocator.TryGet<DamageSystem>(out var damageSystem))
                {
                    damageSystem.ApplyDamage("current", damage, collision.contacts[0].normal, collision.rigidbody != null ? collision.rigidbody.mass : 1000f);
                }

                if (ServiceLocator.TryGet<AudioManager>(out var audio))
                    audio.PlayCollision();
            }
        }
    }
}