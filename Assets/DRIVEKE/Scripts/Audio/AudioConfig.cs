using System.Collections;
using System.Collections.Generic;
using UnityEngine;
using DRIVEKE.Core;

namespace DRIVEKE.Audio
{
    /// <summary>
    /// ScriptableObject for audio configuration.
    /// </summary>
    [CreateAssetMenu(fileName = "AudioConfig", menuName = "DRIVE KE/Audio Configuration")]
    public class AudioConfig : ScriptableObject
    {
        [Header("Engine Sounds")]
        public AudioClip engineIdleClip;
        public AudioClip engineRevClip;
        public AudioClip engineStartClip;
        public AudioClip engineStopClip;
        public float enginePitchMin = 0.5f;
        public float enginePitchMax = 2.0f;
        public float engineVolumeMin = 0.3f;
        public float engineVolumeMax = 1.0f;

        [Header("UI Sounds")]
        public AudioClip buttonClickClip;
        public AudioClip confirmClip;
        public AudioClip noticeClip;
        public AudioClip unlockClip;
        public AudioClip levelUpClip;
        public AudioClip missionCompleteClip;
        public AudioClip missionFailedClip;
        public AudioClip errorClip;

        [Header("Vehicle SFX")]
        public AudioClip hornClip;
        public AudioClip brakeClip;
        public AudioClip tireSquealClip;
        public AudioClip collisionClip;
        public AudioClip indicatorClickClip;
        public AudioClip gearShiftClip;
        public AudioClip handbrakeClip;

        [Header("Environment")]
        public AudioClip cityAmbienceClip;
        public AudioClip trafficAmbienceClip;
        public AudioClip birdsClip;
        public AudioClip windClip;
        public AudioClip rainClip;
        public AudioClip thunderClip;

        [Header("Music")]
        public AudioClip mainMenuMusic;
        public AudioClip garageMusic;
        public AudioClip gameplayMusic;
        public AudioClip missionResultsMusic;
        public AudioClip drivingSchoolMusic;

        [Header("Volume Defaults")]
        public float masterVolume = 0.85f;
        public float musicVolume = 0.55f;
        public float sfxVolume = 0.9f;
        public float engineVolume = 0.75f;
        public float environmentVolume = 0.7f;

        [Header("Mixer")]
        public AudioMixer audioMixer;
        public AudioMixerGroup masterGroup;
        public AudioMixerGroup musicGroup;
        public AudioMixerGroup sfxGroup;
        public AudioMixerGroup engineGroup;
        public AudioMixerGroup environmentGroup;
    }
}