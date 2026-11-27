using System.Collections;
using System.Collections.Generic;
using UnityEngine;
using DRIVEKE.Core;

namespace DRIVEKE.Vehicle
{
    /// <summary>
    /// Handles player input for the drivable vehicle.
    /// Supports touch screen controls and optional tilt steering.
    /// Fires events that other systems (PhysicsController, HUD, etc.) subscribe to.
    /// </summary>
    public sealed class VehicleInputController : MonoBehaviour
    {
        [Header("Touch Controls")]
        public GameObject touchSteeringWheel;
        public float steeringSensitivity = 1f;
        public AcceleratorBrakeButtons acceleratorBrake;
        public GearShiftButtons gearShift;
        public IndicatorButtons indicatorButtons;
        public HornButton hornButton;
        public CameraSwitchButton cameraSwitchButton;
        public HandbrakeButton handbrakeButton;

        [Header("Tilt/Steering Settings")]
        public bool useTiltSteering = false;
        public float tiltSensitivity = 0.2f;
        public float minTiltAngle = -30f;
        public float maxTiltAngle = 30f;

        [Header("Settings Reference")]
        public SettingsManager settings;

        private VehiclePhysicsController physics;
        private float currentSteering = 0f;
        private float targetSteering = 0f;
        private float acceleration = 0f;
        private float brake = 0f;
        private bool handbrake = false;
        private int gearInput = 0; // -1 = down, 1 = up
        private bool leftIndicatorPressed = false;
        private bool rightIndicatorPressed = false;

        private void Awake()
        {
            physics = GetComponent<VehiclePhysicsController>();
            if (physics == null)
            {
                Debug.LogError("VehicleInputController requires VehiclePhysicsController component.");
                enabled = false;
                return;
            }

            // Subscribe to game events if needed
            if (settings == null)
                settings = ServiceLocator.Get<SettingsManager>();
        }

        private void FixedUpdate()
        {
            if (physics == null) return;

            HandleInput();
            ApplyInputToPhysics();
        }

        private void HandleInput()
        {
            // Check control mode from settings
            if (settings != null && settings.TiltSteeringEnabled)
            {
                HandleTiltSteering();
            }
            else
            {
                HandleTouchSteering();
            }

            // Acceleration and brake are handled via UI buttons
            // (acceleratorBrake, brake handled separately)

            // Gear input
            if (gearShift != null)
            {
                gearInput = gearShift.GetGearInput();
            }

            // Indicators
            if (indicatorButtons != null)
            {
                leftIndicatorPressed = indicatorButtons.LeftIndicatorActive;
                rightIndicatorPressed = indicatorButtons.RightIndicatorActive;
            }

            // Horn
            if (hornButton != null && hornButton.IsPressed)
            {
                // Could raise an event or find AudioManager to play horn
                AudioManager.Instance?.PlayHorn();
            }

            // Camera switch
            if (cameraSwitchButton != null && cameraSwitchButton.WasPressedThisFrame)
            {
                CameraMode nextMode = (DRIVEKE.Camera.CameraMode)(
                    ((int)ServiceLocator.Get<CameraController>().currentMode + 1) %
                    System.Enum.GetNames(typeof(DRIVEKE.Camera.CameraMode)).Length);
                ServiceLocator.Get<CameraController>()?.SetMode(nextMode);
            }

            // Handbrake
            if (handbrakeButton != null)
            {
                handbrake = handbrakeButton.IsPressed;
                if (handbrake)
                    physics.ToggleHandbrake();
                else
                    // Could release handbrake on button up
                    ;
            }
        }

        private void HandleTouchSteering()
        {
            // If we have a touch steering wheel UI element
            if (touchSteeringWheel != null)
            {
                // Simple touch drag handling would go here
                // For now, we'll use mouse/Keyboard as fallback in editor
                if (Input.touchCount > 0)
                {
                    Touch touch = Input.GetTouch(0);
                    if (touch.phase == TouchPhase.Moved || touch.phase == TouchPhase.Stationary)
                    {
                        // Calculate steering based on touch position relative to wheel center
                        // This is simplified - real implementation would detect touch on wheel graphic
                        float touchDelta = touch.deltaPosition.x * steeringSensitivity * 0.1f;
                        targetSteering = Mathf.Clamp(touchDelta, -maxSteeringAngle, maxSteeringAngle);
                    }
                }
                else if (Input.GetMouseButton(0))
                {
                    float mouseDelta = Input.GetAxis("Mouse X") * steeringSensitivity;
                    targetSteering = Mathf.Clamp(mouseDelta, -maxSteeringAngle, maxSteeringAngle);
                }
            }
            else
            {
                // Fallback: keyboard/ mouse input
                targetSteering = Input.GetAxis("Steering") * maxSteeringAngle;
            }
        }

        private void HandleTiltSteering()
        {
            // Use device acceleration
            if (Input.acceleration != Vector3.zero)
            {
                float tilt = Input.acceleration.x * tiltSensitivity;
                // Clamp tilt angle
                tilt = Mathf.Clamp(tilt, minTiltAngle / 30f, maxTiltAngle / 30f);
                targetSteering = tilt * maxSteeringAngle;
            }
        }

        private void ApplyInputToPhysics()
        {
            // Smoothly interpolate steering
            currentSteering = Mathf.Lerp(currentSteering, targetSteering, 0.1f);
            physics.frontLeftCollider.steerAngle = currentSteering;
            physics.frontRightCollider.steerAngle = currentSteering;

            // Acceleration and brake
            // These would normally come from the UI buttons' input state
            // For now, use simple input axes as placeholder
            acceleration = Input.GetAxis("Gas");
            brake = Input.GetAxis("Brake");

            if (acceleration > 0.1f)
            {
                // Apply torque through the physics controller
                // The physics controller handles this in its FixedUpdate
                // We just signal here
            }

            if (brake > 0.1f)
            {
                // Apply braking
            }

            // Gear shifting
            if (gearInput != 0)
            {
                physics.ShiftGear(gearInput);
                gearInput = 0; // consume input
            }

            // Handbrake already handled in input handling
        }

        // Public methods for UI buttons to call
        public void OnAccelerate()
        {
            acceleration = 1f;
        }

        public void OnReleaseAccelerate()
        {
            acceleration = 0f;
        }

        public void OnBrake()
        {
            brake = 1f;
        }

        public void OnReleaseBrake()
        {
            brake = 0f;
        }

        public void OnLeftIndicator()
        {
            leftIndicatorPressed = !leftIndicatorPressed;
            physics?.SetIndicatorState(leftIndicatorPressed, false);
        }

        public void OnRightIndicator()
        {
            rightIndicatorPressed = !rightIndicatorPressed;
            physics?.SetIndicatorState(false, rightIndicatorPressed);
        }

        public void OnHornPress()
        {
            if (hornButton != null)
            {
                // Play horn sound via AudioManager
                AudioManager.Instance?.PlayHorn();
            }
        }

        public void OnCameraSwitchPress()
        {
            if (cameraSwitchButton != null && cameraSwitchButton.WasPressedThisFrame)
            {
                CameraMode nextMode = (DRIVEKE.Camera.CameraMode)(
                    ((int)ServiceLocator.Get<CameraController>().currentMode + 1) %
                    System.Enum.GetNames(typeof(DRIVEKE.Camera.CameraMode)).Length);
                ServiceLocator.Get<CameraController>()?.SetMode(nextMode);
            }
        }
    }
}