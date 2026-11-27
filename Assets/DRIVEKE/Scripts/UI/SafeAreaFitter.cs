using UnityEngine;

namespace DRIVEKE.UI
{
    /// <summary>
    /// Keeps landscape UI inside Android cutouts, nav bars and rounded display safe areas.
    /// </summary>
    [RequireComponent(typeof(RectTransform))]
    public sealed class SafeAreaFitter : MonoBehaviour
    {
        private RectTransform _rect;
        private Rect _lastSafeArea;

        private void Awake()
        {
            _rect = GetComponent<RectTransform>();
            Apply(true);
        }

        private void Update()
        {
            Apply(false);
        }

        public void Apply(bool force)
        {
            Rect safe = Screen.safeArea;
            if (!force && safe == _lastSafeArea)
            {
                return;
            }

            _lastSafeArea = safe;
            Vector2 min = safe.position;
            Vector2 max = safe.position + safe.size;

            if (Screen.width <= 0 || Screen.height <= 0)
            {
                return;
            }

            min.x /= Screen.width;
            min.y /= Screen.height;
            max.x /= Screen.width;
            max.y /= Screen.height;

            _rect.anchorMin = min;
            _rect.anchorMax = max;
            _rect.offsetMin = Vector2.zero;
            _rect.offsetMax = Vector2.zero;
        }
    }
}
