using System.Collections;
using System.Collections.Generic;
using UnityEngine;
using DRIVEKE.Core;

namespace DRIVEKE.Traffic
{
    /// <summary>
    /// Controls traffic light states: Red, Yellow, Green.
    /// Manages timing and transitions.
    /// </summary>
    public sealed class TrafficLightController : MonoBehaviour
    {
        [Header("Light States")]
        public Light redLight;
        public Light yellowLight;
        public Light greenLight;

        [Header("Timing")]
        public float redDuration = 10f;
        public float yellowDuration = 3f;
        public float greenDuration = 10f;
        public bool isTimerBased = true;

        [Header("State")]
        public TrafficLightState currentState = TrafficLightState.Red;
        public float timer = 0f;

        [Header("Connected Lights")]
        public TrafficLightController[] connectedLights; // for synchronized intersections

        public enum TrafficLightState
        {
            Red,
            Yellow,
            Green
        }

        private void Start()
        {
            SetState(currentState);
        }

        private void Update()
        {
            if (!isTimerBased) return;

            timer += Time.deltaTime;

            switch (currentState)
            {
                case TrafficLightState.Red:
                    if (timer >= redDuration)
                    {
                        SetState(TrafficLightState.Green);
                        timer = 0f;
                    }
                    break;
                case TrafficLightState.Green:
                    if (timer >= greenDuration)
                    {
                        SetState(TrafficLightState.Yellow);
                        timer = 0f;
                    }
                    break;
                case TrafficLightState.Yellow:
                    if (timer >= yellowDuration)
                    {
                        SetState(TrafficLightState.Red);
                        timer = 0f;
                    }
                    break;
            }
        }

        /// <summary>
        /// Set the traffic light state.
        /// </summary>
        public void SetState(TrafficLightState state)
        {
            currentState = state;

            // Update light visuals
            if (redLight != null)
                redLight.enabled = (state == TrafficLightState.Red);
            if (yellowLight != null)
                yellowLight.enabled = (state == TrafficLightState.Yellow);
            if (greenLight != null)
                greenLight.enabled = (state == TrafficLightState.Green);

            // Notify connected lights
            if (connectedLights != null)
            {
                foreach (var light in connectedLights)
                {
                    if (light != null && light != this)
                    {
                        // Synchronized: opposite state
                        light.SetState(GetOppositeState(state));
                    }
                }
            }
        }

        private TrafficLightState GetOppositeState(TrafficLightState state)
        {
            switch (state)
            {
                case TrafficLightState.Red:
                    return TrafficLightState.Green;
                case TrafficLightState.Green:
                    return TrafficLightState.Red;
                case TrafficLightState.Yellow:
                    return TrafficLightState.Yellow;
                default:
                    return TrafficLightState.Red;
            }
        }

        /// <summary>
        /// Check if vehicles should stop at this light.
        /// </summary>
        public bool ShouldStop()
        {
            return currentState == TrafficLightState.Red || currentState == TrafficLightState.Yellow;
        }

        /// <summary>
        /// Check if vehicles can go.
        /// </summary>
        public bool CanGo()
        {
            return currentState == TrafficLightState.Green;
        }

        /// <summary>
        /// Force a state change (e.g., for emergency vehicles).
        /// </summary>
        public void ForceState(TrafficLightState state)
        {
            SetState(state);
            timer = 0f;
        }
    }
}