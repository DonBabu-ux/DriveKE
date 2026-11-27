using System;
using System.Collections;
using System.Collections.Generic;
using UnityEngine;
using UnityEngine.SceneManagement;

namespace DRIVEKE.Core
{
    /// <summary>
    /// Owns scene transitions and reports missing scenes instead of leaving a frozen loading screen.
    /// </summary>
    public sealed class SceneManagerController : MonoBehaviour
    {
        private void Awake()
        {
            DontDestroyOnLoad(gameObject);
        }

        public bool IsSceneInBuild(string sceneName)
        {
            if (string.IsNullOrEmpty(sceneName))
            {
                return false;
            }

            int count = SceneManager.sceneCountInBuildSettings;
            for (int i = 0; i < count; i++)
            {
                string path = SceneUtility.GetScenePathByBuildIndex(i);
                string name = System.IO.Path.GetFileNameWithoutExtension(path);
                if (name == sceneName)
                {
                    return true;
                }
            }

            return false;
        }

        public IEnumerator LoadSceneRoutine(string sceneName, Action<bool, string> onComplete)
        {
            if (!IsSceneInBuild(sceneName))
            {
                onComplete?.Invoke(false, "Scene '" + sceneName + "' is not in Build Settings.");
                yield break;
            }

            AsyncOperation operation = SceneManager.LoadSceneAsync(sceneName);
            if (operation == null)
            {
                onComplete?.Invoke(false, "Unity could not start loading '" + sceneName + "'.");
                yield break;
            }

            operation.allowSceneActivation = true;
            while (!operation.isDone)
            {
                yield return null;
            }

            onComplete?.Invoke(true, null);
        }
    }
}
