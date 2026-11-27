// DRIVE KE - Visual Prototype
// Screen navigation and basic interactions

let currentScreen = 'main-menu';

function showScreen(screenName) {
    const screens = document.querySelectorAll('.screen');
    screens.forEach(screen => {
        screen.classList.add('hidden');
    });

    const targetScreen = document.getElementById('screen-' + screenName);
    if (targetScreen) {
        targetScreen.classList.remove('hidden');
        currentScreen = screenName;
    }
}

// Initialize
document.addEventListener('DOMContentLoaded', () => {
    showScreen('main-menu');
});

// Simple steering wheel drag interaction
const steeringWheel = document.querySelector('.steering-wheel');
if (steeringWheel) {
    let isDragging = false;
    let startX = 0;
    let rotation = 0;

    steeringWheel.addEventListener('mousedown', (e) => {
        isDragging = true;
        startX = e.clientX;
    });

    document.addEventListener('mousemove', (e) => {
        if (isDragging) {
            const delta = e.clientX - startX;
            rotation = Math.max(-90, Math.min(90, delta * 0.5));
            steeringWheel.style.transform = `rotate(${rotation}deg)`;
        }
    });

    document.addEventListener('mouseup', () => {
        if (isDragging) {
            isDragging = false;
            // Spring back
            steeringWheel.style.transition = 'transform 0.3s ease';
            steeringWheel.style.transform = 'rotate(0deg)';
            setTimeout(() => {
                steeringWheel.style.transition = '';
            }, 300);
        }
    });

    // Touch support
    steeringWheel.addEventListener('touchstart', (e) => {
        isDragging = true;
        startX = e.touches[0].clientX;
        e.preventDefault();
    });

    document.addEventListener('touchmove', (e) => {
        if (isDragging) {
            const delta = e.touches[0].clientX - startX;
            rotation = Math.max(-90, Math.min(90, delta * 0.5));
            steeringWheel.style.transform = `rotate(${rotation}deg)`;
            e.preventDefault();
        }
    });

    document.addEventListener('touchend', () => {
        if (isDragging) {
            isDragging = false;
            steeringWheel.style.transition = 'transform 0.3s ease';
            steeringWheel.style.transform = 'rotate(0deg)';
            setTimeout(() => {
                steeringWheel.style.transition = '';
            }, 300);
        }
    });
}

// Indicator button toggles
document.querySelectorAll('.indicator-btn').forEach(btn => {
    btn.addEventListener('click', () => {
        btn.classList.toggle('active');
    });
});

// Speedometer needle animation
const speedNeedle = document.querySelector('.speed-needle');
if (speedNeedle) {
    let angle = -45;
    setInterval(() => {
        angle += (Math.random() - 0.5) * 10;
        angle = Math.max(-45, Math.min(45, angle));
        speedNeedle.style.transform = `rotate(${angle}deg)`;
    }, 500);
}

// Boot progress animation
const bootFill = document.querySelector('.boot-progress-fill');
const bootPercent = document.querySelector('.boot-percent');
if (bootFill && bootPercent) {
    let progress = 0;
    setInterval(() => {
        progress = Math.min(100, progress + Math.random() * 5);
        bootFill.style.width = progress + '%';
        bootPercent.textContent = Math.round(progress) + '%';
        if (progress >= 100) {
            progress = 0;
        }
    }, 300);
}

// Mini-map player dot movement
const playerDot = document.querySelector('.player-dot');
if (playerDot) {
    let x = 50;
    let y = 50;
    setInterval(() => {
        x += (Math.random() - 0.5) * 8;
        y += (Math.random() - 0.5) * 8;
        x = Math.max(10, Math.min(90, x));
        y = Math.max(10, Math.min(90, y));
        playerDot.style.left = x + '%';
        playerDot.style.top = y + '%';
    }, 800);
}

console.log('DRIVE KE Visual Prototype loaded');
