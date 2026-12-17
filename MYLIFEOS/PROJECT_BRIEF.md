MASTER DEVELOPMENT PROMPT — MYLIFEOS (M.Y.O.S.)

Build a Premium iPhone-Inspired, Glassmorphism Personal Life Operating System for Android

1. PROJECT IDENTITY

Build a complete, production-quality Android application called MyLifeOS (M.Y.O.S.) — My Life Operating System.

MyLifeOS is a personal digital life-management platform that brings together a person's finances, daily activities, documents, receipts, shopping, tasks, diary, notes, contacts, phone usage and personal analytics into one intelligent application.

The application should feel like a personal operating system rather than an ordinary productivity, budgeting or diary application.

The objective is to give users one beautiful, intelligent and private environment where they can manage, understand and organize their everyday lives.

Core philosophy:

- Your life, organized in one place.
- Your data belongs to you.
- Your information stays on your device.
- Your application works without internet.
- Your daily life becomes easier to understand.

2. ABSOLUTE ARCHITECTURAL REQUIREMENTS

This is an OFFLINE-FIRST, LOCAL-ONLY APPLICATION.

Do not build a backend for the initial release.

Do not introduce unnecessary server dependencies.

The application must work independently without:

- Node.js servers.
- Express.js APIs.
- MySQL databases.
- Firebase.
- Cloudinary.
- Remote notification services.
- Push notification infrastructure.
- Mandatory internet connectivity.
- User accounts requiring online authentication.

All core functionality must run locally on the Android device.

Required technology stack

Frontend

- React Native.
- TypeScript preferred.
- React Navigation.
- Reusable component architecture.
- Native Android integrations where required.

Local database

- SQLite.
- Persistent local records.
- Proper relational data modelling.
- Database migrations.
- Indexed search fields.
- Transaction-safe database operations.

Local storage

- Android application-private storage.
- Local media directories.
- Secure file handling.
- Persistent document references.

Local security

- Android Keystore where appropriate.
- Encrypted sensitive records.
- PIN authentication.
- Biometric authentication.
- Automatic application locking.

Notifications

- Android local notifications.
- Local notification scheduling.
- Android AlarmManager or an appropriate scheduling mechanism.
- WorkManager for deferrable background tasks.
- Notification channels.
- No remote push notification service.

Use compatible, maintained React Native libraries. Verify package compatibility before installation.

3. VISUAL DESIGN DIRECTION — PREMIUM IPHONE EXPERIENCE

This is one of the most important requirements.

The application must have an exceptionally polished interface inspired by modern iPhone applications and Apple's contemporary Liquid Glass design language.

Do not make it look like a generic Android application.

Do not simply place transparent cards over a background and call it glassmorphism.

Create an intentional, consistent visual system.

A. Overall appearance

Use:

- Premium iOS-inspired layouts.
- Liquid Glass-inspired translucent surfaces.
- Sophisticated typography.
- Smooth rounded corners.
- Carefully controlled shadows.
- Subtle depth and layering.
- Refined spacing.
- Beautiful iconography.
- Elegant transitions.
- Clean information hierarchy.

The application should feel modern, expensive, calm and professional.

B. Glassmorphism implementation

Use realistic glass-inspired materials.

Glass surfaces should feature:

- Background blur.
- Semi-transparent backgrounds.
- Subtle white or theme-aware borders.
- Soft inner highlights.
- Carefully controlled shadows.
- Layered transparency.
- Proper foreground/background contrast.

Use glass effects for:

- Floating navigation.
- Quick-action panels.
- Dashboard summary cards.
- Bottom sheets.
- Context menus.
- Modal windows.
- Floating action buttons.
- Notification-style in-app alerts.
- Media preview panels.

Avoid using glass on every single element.

Important information must remain readable.

Use different glass intensities depending on the component.

C. Colour system

Create two complete themes.

Light theme

- Soft off-white backgrounds.
- Clean neutral surfaces.
- Subtle grey separators.
- Elegant dark typography.
- A restrained primary accent colour.
- Light translucent glass surfaces.

Dark theme

- Deep charcoal and near-black backgrounds.
- Layered dark translucent surfaces.
- Bright but controlled accent colours.
- Clear foreground contrast.
- Subtle highlights and borders.

Allow users to switch between:

- Light mode.
- Dark mode.
- Follow system settings.

Avoid excessive gradients, neon colours, artificial glowing effects and stereotypical AI-dashboard styling.

D. Typography

Use a clean, modern type system inspired by Apple's San Francisco typography.

Use an available Android-compatible alternative such as Inter or a suitable system font.

Create distinct typography levels for:

- Screen titles.
- Section headings.
- Financial figures.
- Descriptions.
- Metadata.
- Buttons.
- Navigation labels.

Large financial numbers should be particularly elegant and readable.

E. Navigation

Create an elegant floating bottom navigation bar inspired by modern iPhone applications.

Suggested tabs:

1. Home.
2. Finance.
3. Planner.
4. Vault.
5. More.

Use beautiful icons and animated active states.

The navigation bar should:

- Have a translucent glass appearance.
- Respect Android safe areas.
- Remain visually separated from scrolling content.
- Support smooth tab transitions.
- Preserve navigation state when switching sections.

The More section should provide access to the remaining modules.

4. ONBOARDING EXPERIENCE

Create a complete first-launch experience.

Welcome screen

Display:

- MyLifeOS branding.
- A beautiful introductory illustration or abstract visual.
- A concise explanation of the application's purpose.
- Get Started button.

Introduction slides

Introduce the main capabilities:

1. Understand your money.
2. Organize your everyday life.
3. Keep documents and memories safe.
4. Understand your phone usage.
5. Own your personal information.

Use elegant transitions and minimal text.

Personalization

Allow users to configure:

- Preferred name.
- Currency.
- First day of the week.
- Theme.
- Notification preferences.
- Basic financial preferences.

Default currency should support Kenyan Shillings (KES), while allowing other currencies.

Security setup

Allow users to:

- Create an application PIN.
- Enable biometric unlocking.
- Configure automatic locking.
- Choose whether sensitive financial and diary information requires additional authentication.

Permission setup

Do not request every permission immediately.

Explain each permission and request it only when the user enables the corresponding feature.

5. HOME — PERSONAL LIFE DASHBOARD

The dashboard is the heart of MyLifeOS.

It should answer:

"What is happening in my life today?"

Create a visually impressive, personalized home screen.

Header

Include:

- Greeting based on local time.
- User's preferred name.
- Current date.
- Profile/settings shortcut.
- Notification centre shortcut.

Use a refined iOS-inspired header.

Daily overview

Show a beautiful summary of:

Finance

- Money received today.
- Money spent today.
- Net cash flow.
- Largest expense.

Planner

- Next task.
- Upcoming appointments.
- Overdue tasks.
- Next scheduled reminder.

Phone intelligence

- Screen time.
- Most-used application.
- Focus status.

Activity

- Steps.
- Walking distance.
- Active time.

Shopping

- Active shopping lists.
- Estimated basket total.
- Remaining shopping budget.

Personal vault

- Recent notes.
- Recently added receipts.
- Latest diary entry.

Dashboard interactions

Every dashboard section must be interactive.

Tapping a summary should open the corresponding module.

Allow users to:

- Rearrange dashboard widgets.
- Hide unwanted sections.
- Customize dashboard layout.
- Select compact or expanded cards.
- Refresh locally calculated summaries.

Include a useful empty state when a module has no records.

6. PERSONAL FINANCE INTELLIGENCE

Create a complete personal finance management module.

Transaction management

Support:

- Money received.
- Money spent.
- Transfers.
- Withdrawals.
- Deposits.
- Other supported transaction types.

Every transaction should have:

- Unique ID.
- Amount.
- Currency.
- Transaction type.
- Date and time.
- Merchant or recipient.
- Category.
- Description.
- Reference number.
- Source.
- Optional receipt attachment.

Allow manual transaction creation, editing and deletion.

Automatic SMS transaction extraction

Where Android permissions and distribution policies allow, support local analysis of supported transaction SMS messages.

Extract:

- Transaction amount.
- Date.
- Sender.
- Recipient.
- Transaction reference.
- Merchant.
- Transaction type.

Do not assume every SMS has the same format.

Use configurable parsing rules.

Provide a review screen before saving uncertain transactions.

Allow users to correct extracted information.

Prevent duplicate transaction imports.

Do not upload SMS content anywhere.

Expense categories

Include:

- Food.
- Transport.
- Education.
- Shopping.
- Airtime.
- Data bundles.
- Subscriptions.
- Housing.
- Entertainment.
- Health.
- Personal.
- Other.

Allow custom categories.

Financial analytics

Provide:

- Daily spending.
- Weekly spending.
- Monthly spending.
- Yearly spending.
- Income versus expenditure.
- Net cash flow.
- Spending averages.
- Category breakdown.
- Largest transactions.
- Recurring expenses.
- Spending trends.

Use beautiful, readable charts.

Financial intelligence

Generate local insights such as:

- Your transport spending increased this week.
- You spent more on shopping this month.
- Your average daily expenditure is KES X.
- You have several recurring expenses.
- Your largest spending category is food.

Use local rules and statistical calculations.

Never fabricate financial insights when insufficient data exists.

7. RECEIPT VAULT

Create a dedicated receipt-management environment.

Users should be able to:

- Import images.
- Import PDF receipts.
- Capture receipts using the camera.
- Store receipts locally.
- Attach receipts to transactions.
- Search receipts.
- Edit receipt metadata.
- Delete receipts.
- Export receipts.

Extract supported information using on-device OCR where available.

Extract:

- Merchant.
- Date.
- Amount.
- Items.
- Transaction reference.
- Category.

Allow manual correction.

Implement duplicate detection.

Provide a beautiful receipt preview with zoom, document navigation and metadata.

All original files must remain accessible offline.

8. SHOPPING AND PRICE ESTIMATOR

Create a complete shopping-list system.

Allow users to:

- Create multiple shopping lists.
- Add products.
- Specify quantities.
- Set estimated prices.
- Set priorities.
- Add notes.
- Mark products as purchased.
- Record actual prices.

Automatically calculate:

- Estimated total.
- Actual total.
- Budget remaining.
- Price difference.

Support:

- Shopping history.
- Personal price history.
- Frequently purchased products.
- Custom shopping categories.

Allow a purchase to be associated with an existing financial transaction.

All calculations must happen locally.

Do not require online product searches.

9. NOTES AND KNOWLEDGE VAULT

Build a premium note-taking experience.

Features:

- Create notes.
- Edit notes.
- Delete notes.
- Search notes.
- Pin important notes.
- Favourite notes.
- Create folders.
- Add tags.
- Attach documents.
- Sort by date.
- Filter by category.

Support a rich but lightweight writing interface.

Include:

- Title.
- Body.
- Creation date.
- Last modified date.
- Tags.
- Attachments.

Provide a clean editor with autosave and recovery after unexpected application closure.

10. PRIVATE DIARY AND LIFE JOURNAL

Create a personal journaling environment.

Features:

- Daily entries.
- Calendar view.
- Timeline view.
- Mood selection.
- Private entries.
- Tags.
- Images.
- Videos.
- Voice recordings.

Allow users to create entries for previous dates.

Support editing and deleting entries.

Provide a chronological life timeline.

Use a privacy lock for sensitive entries.

All diary content and attachments must remain local.

11. DAY PLANNER AND TASK MANAGER

Create a complete daily planning system.

Task management

Support:

- Task creation.
- Task editing.
- Task deletion.
- Task completion.
- Priority levels.
- Due dates.
- Recurring tasks.
- Categories.
- Descriptions.
- Subtasks.

Priority levels:

- Low.
- Normal.
- High.
- Urgent.

Daily planner

Provide:

- Timeline view.
- Daily schedule.
- Weekly view.
- Upcoming tasks.
- Overdue tasks.
- Completed tasks.

Allow users to allocate time blocks.

Calendar

Build an integrated calendar with:

- Monthly view.
- Weekly view.
- Daily view.
- Scheduled activities.
- Tasks.
- Personal events.
- Reminders.

Support recurring events.

12. LOCAL NOTIFICATION AND REMINDER ENGINE

THIS IS A CRITICAL REQUIREMENT.

MyLifeOS must generate notifications directly on the Android device.

There is NO SERVER.

There is NO Firebase Cloud Messaging.

There is NO remote push infrastructure.

There is NO requirement for internet access.

Notifications must work independently.

Notification categories

Implement separate notification channels for:

1. Task reminders.
2. Calendar reminders.
3. Financial reminders.
4. Shopping reminders.
5. Daily summaries.
6. Personal habits.
7. Important alerts.

Notification scheduling

When a user creates a task or reminder:

1. Save the record in SQLite.
2. Calculate its scheduled notification time.
3. Schedule a local Android notification.
4. Store its notification identifier.
5. Display it when the scheduled time arrives.
6. Update or cancel the scheduled notification when the record changes.

Notification actions

Where supported, allow users to:

- Mark task as complete.
- Snooze.
- Open the relevant screen.
- Dismiss.
- View details.

Smart reminders

Support:

- One-time reminders.
- Daily reminders.
- Weekly reminders.
- Monthly reminders.
- Custom recurring reminders.
- Advance reminders.
- Multiple reminders per event.

Daily briefing

Allow users to schedule a daily summary containing:

- Today's tasks.
- Upcoming appointments.
- Outstanding reminders.
- Financial summary.
- Important activities.

Reliability requirements

Use appropriate Android-compatible local scheduling mechanisms.

Handle:

- Application restarts.
- Device reboots.
- Notification permission denial.
- Android battery optimization.
- Time-zone changes.
- Date and time changes.
- Updated or deleted reminders.

Re-register pending notifications after device reboot where necessary.

For exact alarms, request the appropriate Android permission only when required.

Do not promise delivery when Android permissions are denied or the manufacturer restricts background execution.

The user must be able to manage notification permissions and preferences inside Settings.

13. PHONE USAGE INTELLIGENCE

Use Android-supported usage statistics.

Request Usage Access only when the user activates this module.

Display:

- Total daily screen time.
- Weekly screen-time trends.
- Most-used applications.
- Least-used applications.
- Application launch frequency.
- Usage distribution.

Create categories:

- Productivity.
- Communication.
- Education.
- Entertainment.
- Social media.
- Other.

Include:

- Daily reports.
- Weekly reports.
- Focus sessions.
- Personal usage goals.
- Optional usage limits.

Clearly distinguish actual Android-supported capabilities from features requiring special access.

Never claim to block or control third-party applications unless the necessary Android mechanism is genuinely implemented and authorized.

14. ACTIVITY AND MOVEMENT

Integrate supported Android sensors and activity APIs.

Display:

- Daily steps.
- Distance.
- Active duration.
- Weekly activity.
- Monthly activity trends.

Where supported, integrate Android Health Connect.

Allow optional local activity history.

Do not fabricate sensor readings.

If no compatible activity source is available, provide manual activity recording and clearly label it.

Location history must be optional and require explicit consent.

15. CONTACTS AND COMMUNICATION INTELLIGENCE

With explicit permission, provide a searchable local contacts directory.

Features:

- Contact names.
- Phone numbers.
- Email addresses.
- Search.
- Duplicate detection.
- Incomplete contact detection.
- Contact labels.
- Favourite contacts.

Do not upload contacts.

Do not silently modify the Android address book.

Future spam intelligence must not claim certainty based on limited local information.

16. GLOBAL SEARCH

Implement a unified search system.

Users should be able to search across:

- Transactions.
- Receipts.
- Notes.
- Documents.
- Diary entries.
- Tasks.
- Shopping lists.
- Contacts.

Provide:

- Search suggestions.
- Recent searches.
- Category filters.
- Date filters.
- Search-result highlighting.

Search must operate offline.

17. SETTINGS AND PERSONALIZATION

Build a comprehensive settings area.

Include:

Appearance

- Light mode.
- Dark mode.
- System theme.
- Accent colour.
- Glass intensity.
- Text scaling.

Security

- PIN.
- Biometrics.
- Automatic locking.
- Privacy controls.

Notifications

- Enable/disable categories.
- Reminder defaults.
- Daily briefing schedule.
- Sound and vibration preferences.

Data management

- Database storage information.
- Local file storage information.
- Export data.
- Import backup.
- Create backup.
- Restore backup.
- Clear selected data.
- Reset application.

Permissions

- Contacts.
- Camera.
- Microphone.
- Notifications.
- Usage Access.
- Location.
- Activity data.

Provide a clear explanation for every permission.

18. LOCAL DATA ARCHITECTURE

SQLite must be the application's primary source of truth.

Create properly normalized database tables for:

- UserPreferences.
- Transactions.
- Categories.
- Receipts.
- ShoppingLists.
- ShoppingItems.
- Notes.
- NoteFolders.
- Tags.
- DiaryEntries.
- MediaAttachments.
- Tasks.
- Subtasks.
- CalendarEvents.
- Reminders.
- NotificationSchedules.
- ContactSnapshots.
- AppUsage.
- ActivityRecords.
- SearchHistory.

Every important record must have:

- A stable unique identifier.
- Creation timestamp.
- Update timestamp.
- Relevant ownership or parent relationship.
- Appropriate indexes.

Use database transactions for operations involving multiple related records.

Never store large media files directly in SQLite. Store their private local file paths and metadata.

Implement:

- Database migrations.
- Backup and restore.
- Referential integrity.
- Duplicate prevention.
- Error recovery.
- Safe deletion.
- Data validation.

19. SECURITY AND PRIVACY

Privacy must be a fundamental feature, not a marketing slogan.

Implement:

- Private application storage.
- Encrypted sensitive information where appropriate.
- PIN protection.
- Biometric protection.
- Secure file access.
- Sensitive-data masking.
- Automatic lock.
- Secure backup handling.

Do not transmit user data.

Do not introduce hidden analytics.

Do not send financial records, diary entries, contacts, SMS messages or location history to external services.

Provide a clear privacy section explaining what stays on the device.

20. PREMIUM INTERACTION AND ANIMATION

The application must feel smooth and responsive.

Implement:

- Spring-based transitions.
- Smooth bottom-sheet animations.
- Animated tab switching.
- Subtle button feedback.
- Animated progress indicators.
- Smooth chart transitions.
- Gesture-based interactions where appropriate.
- Elegant loading states.
- Haptic feedback where supported.

Avoid unnecessary animations.

Respect Android reduced-motion and accessibility preferences.

21. REQUIRED SCREENS

Build the actual screens, not just the dashboard.

The application must include:

1. Splash screen.
2. Welcome screen.
3. Onboarding.
4. Personalization.
5. Security setup.
6. Home dashboard.
7. Finance overview.
8. Transaction history.
9. Add transaction.
10. Transaction details.
11. Financial analytics.
12. Receipt vault.
13. Receipt import.
14. Receipt preview.
15. Shopping dashboard.
16. Shopping-list details.
17. Notes dashboard.
18. Note editor.
19. Document vault.
20. Diary dashboard.
21. Diary editor.
22. Diary calendar.
23. Planner dashboard.
24. Task details.
25. Task creation.
26. Calendar.
27. Reminder management.
28. Notification preferences.
29. Phone usage dashboard.
30. Focus management.
31. Activity dashboard.
32. Contacts directory.
33. Global search.
34. Profile.
35. Settings.
36. Security settings.
37. Data management.
38. Backup and restore.
39. Privacy information.
40. About MyLifeOS.

Every screen must have working navigation, appropriate controls, empty states, loading states and error handling.

22. USER EXPERIENCE REQUIREMENTS

The application must be intuitive.

Avoid overcrowded screens.

Use contextual actions.

Use confirmation dialogs for destructive operations.

Provide undo functionality where appropriate.

Use autosave for notes and diary entries.

Preserve user input when navigating away from a form.

Show clear feedback after every important action.

Ensure the application works on different Android screen sizes.

Respect status-bar and navigation-bar insets.

Test keyboard behavior and scrolling.

Make touch targets accessible.

23. PERFORMANCE REQUIREMENTS

The application should run efficiently on ordinary Android smartphones, including devices with limited RAM and storage.

Optimize:

- SQLite queries.
- List rendering.
- Image loading.
- Local file access.
- Chart rendering.
- Background operations.
- Notification scheduling.

Use pagination or virtualization for large histories.

Avoid loading entire media libraries into memory.

Avoid unnecessary background processing.

24. DEVELOPMENT AND IMPLEMENTATION RULES

Do not build a static UI prototype.

Do not create buttons that do nothing.

Do not use fake financial data as real user information.

Do not use mock notification delivery.

Do not substitute hardcoded values for database-backed functionality.

Every implemented module must connect to its actual local data source.

Build reusable components and a consistent design system.

Maintain a clean, modular project structure.

Implement proper error handling.

Use actual Android APIs for native functionality.

Where a capability is restricted by Android, explain the limitation and provide the closest legitimate implementation.

Do not silently remove features because they are difficult.

If a feature requires a native module, implement the module or clearly document the missing integration.

25. IMPLEMENTATION ROADMAP

Build in the following stages.

Phase 1 — Foundation

- React Native project.
- Design system.
- iOS-inspired glass UI.
- Navigation.
- SQLite.
- Local file storage.
- Security foundation.

Phase 2 — Personal Core

- Dashboard.
- Tasks.
- Planner.
- Calendar.
- Shopping.
- Notes.
- Diary.

Phase 3 — Notifications

- Native local notification engine.
- Scheduling.
- Recurring reminders.
- Daily briefing.
- Reboot recovery.
- Notification settings.

Phase 4 — Finance

- Transactions.
- Categories.
- SMS extraction where permitted.
- Receipt vault.
- Financial analytics.

Phase 5 — Phone Intelligence

- Usage statistics.
- Focus management.
- Activity integration.
- Contacts.

Phase 6 — Advanced Intelligence

- Cross-module analytics.
- Spending pattern detection.
- Behavioural insights.
- Smart categorization.
- Personalized daily summaries.

Phase 7 — Testing and Production

- Database integrity tests.
- Offline tests.
- Notification tests.
- Permission tests.
- Security tests.
- Performance optimization.
- Android APK generation.

26. FINAL QUALITY EXPECTATION

The final application must look and behave like a premium consumer application.

The visual quality should be comparable to carefully designed modern iOS applications.

The functionality should be comparable to a collection of well-integrated personal management applications.

The architecture should remain lightweight, private, reliable and entirely usable offline.

Prioritize excellent design, real functionality, data integrity and user privacy over unnecessary complexity.

FINAL NON-NEGOTIABLE REQUIREMENT:

Build MyLifeOS as an Android-native, offline-first personal life operating system with an elegant iPhone-inspired Liquid Glass interface, a persistent SQLite database, private local storage and a fully functional Android local notification engine.

It must not depend on a backend or remote notification service to perform its core functions.

The user should be able to install the APK, open it, configure it and manage their digital life even when the phone has absolutely no internet connection.

MYLIFEOS — YOUR LIFE. YOUR DATA. YOUR CONTROL.

MYLIFEOS — EXISTING PROJECT TAKEOVER, PREMIUM REDESIGN, FEATURE EXPANSION, TESTING AND DEPLOYMENT

YOUR ROLE

You are taking over an existing, partially or substantially developed software project as its lead senior React Native engineer, UI/UX designer, Android integration engineer, QA engineer and deployment engineer.

You are NOT starting a new project.

You are NOT creating a demonstration application.

You are NOT rebuilding the project from scratch.

You are continuing development of an existing application, improving its appearance, completing missing functionality, fixing existing problems, testing the result on a physical Android phone and pushing the finished changes to GitHub.

Your responsibility is to understand the existing project before making any modifications.

---

1. EXISTING PROJECT

GitHub repository:

https://github.com/DonBabu-ux/MY-LIFE-OS

Project name: MyLifeOS (M.Y.O.S.)

Meaning: My Life Operating System.

Platform: Android.

Existing architecture: React Native + TypeScript.

The repository already contains its application structure, development configuration, documentation, tests and update infrastructure.

The repository includes:

- app/
- server/
- shared/
- docs/
- scripts/
- tests/
- .github/workflows/
- Existing package configurations.
- Existing Android application infrastructure.
- Existing OTA update infrastructure.

The repository README documents React Native 0.76, TypeScript, SQLite through SQLCipher/op-sqlite, React Navigation, Zustand, Redux Toolkit, React Query and Reanimated.

These are existing project details, not instructions to replace everything.

ABSOLUTE RULE

Work inside the existing repository.

Preserve existing functionality, folder structures, naming conventions, database architecture, application identity, Android configuration and update mechanisms unless a demonstrable technical problem requires a change.

Do not create a second application alongside the existing application.

Do not replace existing working implementations with unnecessary alternatives.

---

2. FIRST TASK — CONNECT, INSPECT AND UNDERSTAND

Before writing or modifying code, inspect the complete repository.

If the project is not already available locally, clone it:

git clone https://github.com/DonBabu-ux/MY-LIFE-OS.git

Inspect:

1. Root directory.
2. app/ directory.
3. Android native project.
4. Navigation architecture.
5. Existing screens.
6. Reusable UI components.
7. Theme and styling system.
8. Database implementation.
9. Existing database schemas and migrations.
10. Local file storage.
11. Notification implementation.
12. Android permissions.
13. State management.
14. Existing business logic.
15. Existing tests.
16. Build configuration.
17. OTA update implementation.
18. GitHub Actions workflows.
19. Existing documentation.
20. Current Git branches and uncommitted changes.

Read AGENTS.md and the existing project documentation before proceeding.

Inspect the actual code instead of relying exclusively on the README.

Produce an internal implementation audit

Identify:

- Features that are already complete.
- Features that are partially implemented.
- Features that are currently broken.
- Features that are missing.
- Screens that need redesign.
- Database capabilities already available.
- Android integrations already available.
- Existing OTA functionality and its configuration.
- Current build and test failures.

Do not unnecessarily duplicate existing features.

Create a clear implementation checklist and use it throughout development.

Do not stop after producing the audit. Continue with the implementation.

---

3. PHYSICAL ANDROID PHONE DEPLOYMENT

Your objective is to get the upgraded application running on my actual Android phone.

Do not merely produce screenshots or a web preview.

First, inspect the available development environment.

Check whether:

- Android SDK is installed.
- Java/JDK is available.
- Android build tools are configured.
- ADB is available.
- A physical Android device is connected.
- USB debugging is enabled.
- The device is authorized.

Useful diagnostic commands:

adb devices
adb shell getprop ro.product.model
adb shell getprop ro.build.version.release

If the phone is connected, identify its existing MyLifeOS installation and package identifier.

Preserve existing application data.

Do not uninstall the existing application if doing so would erase user data.

Build the updated application using the existing Android project configuration.

Install the APK on the connected phone using an appropriate safe update method.

If the signing configuration requires the existing signing key, use it. Never replace signing credentials or create an incompatible signing identity without authorization.

If the phone is unavailable, continue development and prepare the APK, but clearly report that physical-device installation remains unverified.

Do not pretend that an installation succeeded when it did not.

---

4. PRIMARY OBJECTIVE — PREMIUM IPHONE-INSPIRED REDESIGN

Transform the existing application's visual appearance into an exceptionally polished iPhone-inspired Android experience.

The design direction is:

Apple-inspired Liquid Glass + premium glassmorphism + modern Android functionality.

The application must still be a native Android application.

Do not make it look like a website wrapped in an APK.

Do not make it look like a generic AI-generated dashboard.

Visual identity

Use:

- Sophisticated Liquid Glass-inspired surfaces.
- Real background blur.
- Layered translucent panels.
- Subtle borders.
- Beautiful typography.
- Smooth spring animations.
- Elegant iconography.
- Refined shadows.
- Consistent spacing.
- Beautiful charts.
- Rounded but controlled geometry.

Avoid:

- Excessive gradients.
- Neon effects.
- Unnecessary glowing borders.
- Oversized cards.
- Excessive floating elements.
- Inconsistent corner radii.
- Cluttered dashboards.

iPhone-inspired interface elements

Implement appropriate equivalents of:

- Dynamic Island-inspired contextual header.
- iOS-style floating navigation.
- Elegant bottom sheets.
- Frosted glass toolbars.
- Smooth modal transitions.
- Contextual menus.
- Interactive charts.
- Premium date pickers.
- Refined switches.
- Beautiful input fields.
- Animated progress indicators.

Do not imitate Apple's branding or present the application as an Apple product.

Themes

Create polished light and dark themes.

Allow:

- Light.
- Dark.
- System default.

Include user-adjustable glass intensity and accent colour where practical.

Existing screens

Redesign the actual screens already in the project.

Do not create alternative screens that are disconnected from existing navigation.

Preserve existing functionality while improving presentation.

Every redesigned component must remain functional.

---

5. DASHBOARD UPGRADE

Make the dashboard the application's central life-control interface.

Display useful information from actual local database records.

Include:

- Greeting and date.
- Financial overview.
- Income and expenses.
- Net cash flow.
- Today's tasks.
- Upcoming appointments.
- Overdue reminders.
- Screen-time summary.
- Activity summary.
- Shopping progress.
- Recent receipts.
- Recent notes.
- Diary shortcuts.

Add a quick-action system.

Users should be able to quickly:

- Add an expense.
- Record income.
- Create a task.
- Create a note.
- Add a diary entry.
- Create a shopping list.
- Schedule a reminder.
- Add an appointment.

Allow dashboard widgets to be rearranged, hidden or customized where practical.

Use actual database information. Never display fabricated financial or activity figures.

---

6. FEATURE EXPANSION — COMPARE AGAINST THE EXISTING PROJECT

Use the previous MyLifeOS full system specification as the functional target.

Audit each module against the existing implementation.

Upgrade or implement missing capabilities without duplicating working functionality.

A. Finance intelligence

Improve:

- Income and expense management.
- Transaction categories.
- Transfers and withdrawals.
- Transaction history.
- Search and filters.
- Spending charts.
- Monthly and weekly summaries.
- Recurring expense detection.
- Unusual spending detection.
- SMS transaction extraction where Android permissions and distribution policies permit.
- Manual correction of extracted transactions.

Support KES as a default currency.

B. Receipt vault

Implement or improve:

- Camera receipt capture.
- Image import.
- PDF import.
- Local OCR.
- Merchant extraction.
- Amount extraction.
- Receipt categorization.
- Duplicate detection.
- Receipt-to-transaction association.
- Searchable receipt history.

C. Shopping

Implement or improve:

- Multiple shopping lists.
- Quantities.
- Estimated prices.
- Actual prices.
- Priorities.
- Shopping budgets.
- Purchase history.
- Price comparison against personal historical prices.

D. Notes and documents

Improve:

- Rich note editing.
- Autosave.
- Folders.
- Tags.
- Search.
- Favourites.
- Attachments.
- Document previews.
- Local file management.

E. Diary

Improve:

- Timeline.
- Calendar.
- Mood tracking.
- Private entries.
- Image attachments.
- Video attachments.
- Voice recordings.
- Search and tags.
- Secure entry access.

F. Planner and calendar

Improve:

- Tasks.
- Subtasks.
- Priorities.
- Deadlines.
- Recurring tasks.
- Time blocks.
- Calendar events.
- Daily schedule.
- Weekly schedule.
- Overdue tasks.
- Completed tasks.

G. Phone intelligence

Where supported by Android, implement:

- Screen-time analytics.
- Application usage.
- Most-used applications.
- Usage trends.
- Focus sessions.
- Personal goals.

Request Usage Access properly.

H. Activity

Where supported, integrate:

- Steps.
- Distance.
- Active time.
- Activity trends.
- Health Connect or supported device sensors.

Clearly distinguish unavailable data from actual zero activity.

I. Contacts

Improve:

- Local contacts directory.
- Search.
- Favourites.
- Duplicate detection.
- Contact labels.

Only access contacts after permission.

J. Global search

Create a unified local search system across:

- Transactions.
- Receipts.
- Notes.
- Documents.
- Diary.
- Tasks.
- Shopping.
- Contacts.

Search must work offline.

---

7. CRITICAL — LOCAL NOTIFICATION ENGINE

This application does not need a server to send notifications.

The notification system must work directly through Android.

Do not introduce Firebase Cloud Messaging.

Do not introduce remote push notifications.

Do not require an online API for reminders.

Inspect the existing implementation first.

Improve it rather than replacing it unnecessarily.

Required notification capabilities

- Task reminders.
- Calendar reminders.
- Financial reminders.
- Shopping reminders.
- Habit reminders.
- Daily briefings.
- Custom reminders.
- Recurring reminders.
- Advance notifications.
- Snooze.
- Dismiss.
- Notification actions.

Technical behaviour

When a reminder is created:

1. Save the reminder in SQLite.
2. Generate a stable notification identifier.
3. Schedule the Android notification.
4. Persist scheduling information.
5. Deliver the notification locally.
6. Support editing and cancellation.
7. Restore pending schedules after device reboot where necessary.

Handle:

- Android 13+ notification permission.
- Exact alarm restrictions.
- Battery optimization.
- Device reboot.
- Time-zone changes.
- Application restarts.
- Duplicate notifications.
- Deleted reminders.

Use suitable Android native scheduling mechanisms.

The application must not falsely claim that a reminder was successfully scheduled if Android permissions or system restrictions prevent it.

Daily briefing

Allow the user to schedule a local daily notification containing:

- Today's tasks.
- Upcoming events.
- Outstanding reminders.
- Financial overview.
- Important activities.

Everything must be generated from local records.

---

8. NEW FEATURES TO CONSIDER ADDING

After understanding the existing codebase, introduce additional features that genuinely improve the MyLifeOS experience.

Do not add features just to increase the number of screens.

Prioritize the following:

A. Life Timeline

A unified chronological timeline of:

- Completed tasks.
- Financial transactions.
- Diary entries.
- Important events.
- Shopping activity.
- Personal milestones.

B. Daily Life Review

Generate an automatic local daily summary.

Show:

- What happened today.
- Money spent.
- Tasks completed.
- Activities recorded.
- Upcoming priorities.

C. Personal Goals

Allow users to create goals involving:

- Saving money.
- Reducing spending.
- Studying.
- Reading.
- Exercise.
- Habits.
- Productivity.

Track progress locally.

D. Savings Goals

Allow users to:

- Create savings targets.
- Record contributions.
- Set deadlines.
- Track progress.
- View projected completion based on actual contribution patterns.

E. Subscription Tracker

Track:

- Subscription name.
- Cost.
- Billing frequency.
- Renewal date.
- Payment method.
- Reminder schedule.

Generate local renewal notifications.

F. Emergency Information Vault

Allow users to securely store selected emergency information, important documents and personal contacts.

Protect sensitive information with appropriate authentication.

G. Data Health Centre

Display:

- Database size.
- Attachment storage.
- Backup status.
- Unbacked-up changes.
- Storage warnings.
- Last backup date.

H. Smart Insights

Generate rule-based local insights across different modules.

For example:

- Spending versus productivity.
- Task completion trends.
- Shopping budget performance.
- Savings progress.
- Daily phone usage trends.

Never manufacture insights from missing data.

---

9. OFFLINE-FIRST ARCHITECTURE

The existing SQLite database remains the primary source of truth.

All core features must work without internet.

Inspect existing database tables and migrations before modifying them.

If new tables or columns are required:

- Add proper migrations.
- Preserve existing records.
- Avoid destructive migrations.
- Add indexes where appropriate.
- Maintain referential integrity.
- Test old database upgrades.

Store documents and media in private application storage.

Do not put large files directly into SQLite.

The optional server directory may remain in the repository, but the application must not depend on it for local functionality.

Do not activate server-dependent features merely to make the application appear more advanced.

---

10. PRESERVE AND VERIFY OTA UPDATE INFRASTRUCTURE

THIS IS A STRICT REQUIREMENT.

The repository already contains an OTA/update workflow.

Do not remove it.

Do not replace it with a new OTA system.

Do not casually change update URLs, signing configuration, package identifiers, release channels or update manifests.

First inspect:

- Existing OTA implementation.
- OtaKit configuration.
- Update workflow.
- GitHub Actions.
- Versioning.
- Build signing.
- Release configuration.
- Existing update checks.

Preserve compatibility with the currently deployed application.

When changing native Android code or native dependencies, determine whether a new APK is required.

Do not assume a JavaScript OTA update can deliver native changes.

Test the existing update mechanism after modifications.

Ensure the installed application can continue receiving compatible OTA updates.

Document any changes to the OTA release process.

---

11. CODE QUALITY AND TESTING

You must test the actual application.

Do not consider a feature complete simply because its screen renders.

Stage 1: Static checks

Run:

- TypeScript checks.
- ESLint if configured.
- Existing project validation scripts.
- Dependency checks.

Fix relevant errors introduced or exposed by the work.

Stage 2: Unit tests

Test:

- Financial calculations.
- Transaction categorization.
- Date handling.
- Recurring tasks.
- Notification scheduling calculations.
- Database operations.
- Search.
- Budget calculations.
- Goal progress.

Stage 3: Database tests

Test:

- Record creation.
- Record updates.
- Record deletion.
- Database migrations.
- Duplicate prevention.
- Foreign-key relationships.
- Backup and restore.
- Existing user-data preservation.

Stage 4: Android tests

Test:

- Application launch.
- Navigation.
- Theme switching.
- Keyboard behaviour.
- Safe areas.
- Permission handling.
- Local notifications.
- Device restart recovery.
- Background scheduling.
- Local file access.
- Offline operation.

Stage 5: Physical-device testing

Use the connected phone.

Test actual screens and interactions.

Inspect Android logs using:

adb logcat

Check for:

- Crashes.
- Native exceptions.
- Missing permissions.
- Database failures.
- Notification failures.
- Rendering problems.
- Excessive memory usage.

Fix issues rather than merely documenting them.

Stage 6: Regression testing

Confirm that previously working functionality still works after the redesign.

Pay particular attention to:

- Database compatibility.
- Existing records.
- OTA updates.
- Navigation.
- Application startup.
- Local storage.

Do not remove a working feature to resolve a visual or architectural problem.

---

12. GITHUB WORKFLOW — FINAL DEPLOYMENT

The existing GitHub repository is the official source of truth.

Repository:

https://github.com/DonBabu-ux/MY-LIFE-OS

Before development:

- Check the current branch.
- Check the latest remote commits.
- Check git status.
- Preserve existing user modifications.
- Never overwrite unrelated work.

During development:

- Make logically grouped changes.
- Keep the project buildable.
- Avoid committing generated secrets.
- Never commit ".env" files containing credentials.
- Never expose signing keys.
- Never commit private user data.

After development:

1. Run the full available test suite.
2. Build the Android application.
3. Test the installed application.
4. Verify OTA compatibility.
5. Review all modified files.
6. Review Git diff.
7. Check for secrets.
8. Commit the changes.
9. Push to the existing GitHub repository.

Use a descriptive commit message, for example:

feat: upgrade MyLifeOS UI, local intelligence and Android functionality

Push to the appropriate existing branch, preferably through a dedicated feature branch and a reviewed merge if the repository workflow requires it.

Do not force-push.

Do not rewrite Git history.

Do not claim the changes are on GitHub until the remote push is confirmed.

If GitHub authentication is unavailable, complete the local work and report exactly what authentication step is needed.

---

13. DEVELOPMENT EXECUTION RULES

You must work autonomously.

Do not ask me to explain code that you can inspect.

Do not ask me which folders contain components before examining the repository.

Do not stop after generating a plan.

Do not spend the entire session producing documentation without implementing the actual changes.

Do not generate a separate sample application.

Do not replace working modules with mock screens.

Do not introduce unnecessary dependencies.

Do not make destructive database changes.

Do not change the application identity.

Do not remove existing OTA functionality.

Do not push untested changes merely to finish quickly.

If an external dependency is unavailable, implement a suitable local alternative or explain the limitation.

If Android restricts a capability, implement the closest legitimate solution.

Maintain a clear record of completed tasks and outstanding issues.

---

14. FINAL ACCEPTANCE CRITERIA

The project is complete only when the following conditions have been addressed.

[ ] Existing repository inspected.

[ ] Existing application architecture understood.

[ ] Existing working functionality preserved.

[ ] Existing screens upgraded.

[ ] Premium iPhone-inspired glassmorphism design implemented.

[ ] Light and dark themes functional.

[ ] Dashboard improved.

[ ] Existing feature gaps addressed.

[ ] New high-value features implemented where feasible.

[ ] SQLite remains the primary source of truth.

---

[Memory note: The user supplied this final continuation after the takeover prompt. It is the authoritative tail from section 9 onward; the earlier duplicate tail is retained above and not deleted.]

SQLite remains the primary source of truth:

All core features must work without internet.

Inspect existing database tables and migrations before modifying them.

If new tables or columns are required:

- Add proper migrations.
- Preserve existing records.
- Avoid destructive migrations.
- Add indexes where appropriate.
- Maintain referential integrity.
- Test old database upgrades.

Store documents and media in private application storage.

Do not put large files directly into SQLite.

The optional server directory may remain in the repository, but the application must not depend on it for local functionality.

Do not activate server-dependent features merely to make the application appear more advanced.

---

# 10. PRESERVE AND VERIFY OTA UPDATE INFRASTRUCTURE

THIS IS A STRICT REQUIREMENT.

The repository already contains an OTA/update workflow.

Do not remove it.

Do not replace it with a new OTA system.

Do not casually change update URLs, signing configuration, package identifiers, release channels or update manifests.

First inspect:
- Existing OTA implementation.
- OtaKit configuration.
- Update workflow.
- GitHub Actions.
- Versioning.
- Build signing.
- Release configuration.
- Existing update checks.

Preserve compatibility with the currently deployed application.

When changing native Android code or native dependencies, determine whether a new APK is required.

Do not assume a JavaScript OTA update can deliver native changes.

Test the existing update mechanism after modifications.

Ensure the installed application can continue receiving compatible OTA updates.

Document any changes to the OTA release process.

---

# 11. CODE QUALITY AND TESTING

You must test the actual application.

Do not consider a feature complete simply because its screen renders.

### Stage 1: Static checks

Run:
- TypeScript checks.
- ESLint if configured.
- Existing project validation scripts.
- Dependency checks.

Fix relevant errors introduced or exposed by the work.

### Stage 2: Unit tests

Test:
- Financial calculations.
- Transaction categorization.
- Date handling.
- Recurring tasks.
- Notification scheduling calculations.
- Database operations.
- Search.
- Budget calculations.
- Goal progress.

### Stage 3: Database tests

Test:
- Record creation.
- Record updates.
- Record deletion.
- Database migrations.
- Duplicate prevention.
- Foreign-key relationships.
- Backup and restore.
- Existing user-data preservation.

### Stage 4: Android tests

Test:
- Application launch.
- Navigation.
- Theme switching.
- Keyboard behaviour.
- Safe areas.
- Permission handling.
- Local notifications.
- Device restart recovery.
- Background scheduling.
- Local file access.
- Offline operation.

### Stage 5: Physical-device testing

Use the connected phone.

Test actual screens and interactions.

Inspect Android logs using:

`adb logcat`

Check for:
- Crashes.
- Native exceptions.
- Missing permissions.
- Database failures.
- Notification failures.
- Rendering problems.
- Excessive memory usage.

Fix issues rather than merely documenting them.

If the phone is unavailable, report that physical-device testing remains unverified.

### Stage 6: Regression testing

Confirm that previously working functionality still works after the redesign.

Pay particular attention to:
- Database compatibility.
- Existing records.
- OTA updates.
- Navigation.
- Application startup.
- Local storage.

Do not remove a working feature to resolve a visual or architectural problem.

---

# 12. NEW FEATURES TO CONSIDER ADDING

After understanding the existing codebase, introduce additional features that genuinely improve MyLifeOS.

Do not add features just to increase the number of screens.

Prioritize:

### A. Life Timeline
A unified chronological timeline of:
- Completed tasks.
- Financial transactions.
- Diary entries.
- Important events.
- Shopping activity.
- Personal milestones.

### B. Daily Life Review
Generate an automatic local daily summary showing:
- What happened today.
- Money spent.
- Tasks completed.
- Activities recorded.
- Upcoming priorities.

### C. Personal Goals
Allow users to create goals involving:
- Saving money.
- Reducing spending.
- Studying.
- Reading.
- Exercise.
- Habits.
- Productivity.

Track progress locally.

### D. Savings Goals
Allow users to:
- Create savings targets.
- Record contributions.
- Set deadlines.
- Track progress.
- View projections based on actual contribution patterns.

### E. Subscription Tracker
Track subscription names, costs, billing frequencies, renewal dates and payment methods. Generate local renewal reminders.

### F. Emergency Information Vault
Allow users to securely store selected emergency information, important documents and personal contacts.

### G. Data Health Centre
Display:
- Database size.
- Attachment storage.
- Backup status.
- Unbacked-up changes.
- Storage warnings.
- Last backup date.

### H. Smart Insights
Generate rule-based local insights across different modules.

Never manufacture insights from missing data.

---

# 13. DEVELOPMENT EXECUTION RULES

You must work autonomously.

Do not ask me to explain code that you can inspect.

Do not ask me which folders contain components before examining the repository.

Do not stop after generating a plan.

Do not spend the entire session producing documentation without implementing the actual changes.

Do not generate a separate sample application.

Do not replace working modules with mock screens.

Do not introduce unnecessary dependencies.

Do not make destructive database changes.

Do not change the application identity.

Do not remove existing OTA functionality.

Do not push untested changes merely to finish quickly.

If an external dependency is unavailable, implement a suitable local alternative or explain the limitation.

If Android restricts a capability, implement the closest legitimate solution.

Maintain a clear record of completed tasks and outstanding issues.

---

# 14. GITHUB WORKFLOW — FINAL DEPLOYMENT

The existing GitHub repository is the official source of truth.

Repository:

https://github.com/DonBabu-ux/MY-LIFE-OS

Before development:
- Check the current branch.
- Check the latest remote commits.
- Check git status.
- Preserve existing user modifications.
- Never overwrite unrelated work.

During development:
- Make logically grouped changes.
- Keep the project buildable.
- Avoid committing generated secrets.
- Never commit `.env` files containing credentials.
- Never expose signing keys.
- Never commit private user data.

After development:

1. Run the full available test suite.
2. Build the Android application.
3. Test the installed application.
4. Verify OTA compatibility.
5. Review all modified files.
6. Review Git diff.
7. Check for secrets.
8. Commit the changes.
9. Push to the existing GitHub repository.

Suggested commit message:

`feat: upgrade MyLifeOS UI, local intelligence and Android functionality`

Push to the appropriate existing branch, preferably through a dedicated feature branch and reviewed merge if required.

Do not force-push.

Do not rewrite Git history.

Do not claim the changes are on GitHub until the remote push is confirmed.

If GitHub authentication is unavailable, complete the local work and report exactly what authentication step is needed.

---

# 15. FINAL ACCEPTANCE CRITERIA

The project is complete only when the following have been addressed:

- [ ] Existing repository inspected.
- [ ] Existing application architecture understood.
- [ ] Existing working functionality preserved.
- [ ] Existing screens upgraded.
- [ ] Premium iPhone-inspired glassmorphism design implemented.
- [ ] Light and dark themes functional.
- [ ] Dashboard improved.
- [ ] Existing feature gaps addressed.
- [ ] New high-value features implemented where feasible.
- [ ] SQLite remains the primary source of truth.
- [ ] Local notifications work without a server.
- [ ] Reminder persistence and scheduling tested.
- [ ] Android permissions handled properly.
- [ ] Existing OTA mechanism preserved and verified.
- [ ] Database migrations tested.
- [ ] TypeScript and project checks pass.
- [ ] Relevant unit and integration tests pass.
- [ ] Android build succeeds.
- [ ] Physical-device installation verified, if device access is available.
- [ ] Existing user data preserved.
- [ ] No critical application crashes remain.
- [ ] Git diff reviewed.
- [ ] No secrets committed.
- [ ] Changes committed and pushed to GitHub.

---

# 16. FINAL ENGINEERING REPORT

At the end, provide a detailed report containing:

### A. Initial audit
- What existed before.
- What was already working.
- What was broken.
- What was missing.

### B. Implemented changes
- UI redesign.
- Features upgraded.
- New features.
- Database changes.
- Android integrations.
- Notification improvements.

### C. Testing results
- Commands executed.
- Tests passed.
- Tests failed.
- Issues resolved.
- Remaining limitations.

### D. Physical device
- Device detected.
- APK build status.
- Installation status.
- Actual application launch status.
- Notification test results.

### E. OTA
- Existing OTA configuration preserved.
- Compatibility test results.
- Any native changes requiring APK distribution.

### F. GitHub
- Branch used.
- Commit hash.
- Push status.
- Files or major modules changed.

### G. Remaining work
- Anything that could not be implemented or verified.
- Permissions requiring user action.
- Features restricted by Android.

---

# FINAL INSTRUCTION

You are upgrading an existing product, not creating a new one.

Take ownership of the existing MyLifeOS codebase.

Understand it, improve it, complete it, test it, install it on the phone and update its existing GitHub repository.

The final result should be a genuinely premium, reliable, beautiful and functional Android personal operating system.

**MYLIFEOS — YOUR LIFE. YOUR DATA. YOUR CONTROL.**

Start by inspecting the repository and connected Android development environment. Then proceed through the entire implementation and deployment process without stopping at the planning stage.

---

# 17. CONTINUATION — MYLIFEOS INTELLIGENCE: COMPLETE ON-DEVICE AI INTEGRATION

Repository:
https://github.com/DonBabu-ux/MY-LIFE-OSthr

You are upgrading an existing, functional MyLifeOS application.

Do not create a new project.

Preserve the existing React, Vite, JavaScript, Capacitor, Android and SQLite architecture.

The objective is to introduce a complete hybrid offline-first AI ecosystem directly into MyLifeOS.

## TARGET DEVICE PROFILE

- Physical RAM: 12 GB or higher (verify actual hardware).
- Internal storage: 128 GB.
- Priority: Balanced performance, intelligence and battery consumption.
- Platform: Android.
- Internet: Optional.
- Backend: Not required for local AI functionality.

## 1. AI ENGINE ARCHITECTURE

Implement a centralized AI orchestration service.

Create provider-independent interfaces for:

- Local language model.
- Speech recognition.
- Speech recording.
- OCR.
- Document scanning.
- PDF generation.
- Cloud AI providers.

The interface must communicate with native Android modules through Capacitor plugins.

Do not attempt to run computationally intensive native AI inference directly in React components.

## 2. LOCAL LANGUAGE MODEL

Primary model:

Gemma 4 E2B Instruction Tuned.

Official model documentation:
https://gemma.ai/deployment/litert/

Model repository:
https://huggingface.co/litert-community/gemma-4-E2B-it-litert-lm

Runtime:
LiteRT-LM.

Investigate the current Android SDK and native integration APIs.

Requirements:

- Download model weights on demand.
- Store models in application-private storage.
- Verify model integrity.
- Support model versioning.
- Show download progress.
- Allow model deletion.
- Load the model asynchronously.
- Support streaming text generation.
- Release model resources when not in use.
- Avoid unnecessary background inference.

Use Gemma for:

- Summarization.
- Humanizing.
- Grammar correction.
- Rewriting.
- Lecture notes.
- Explanations.
- Study guides.
- Flashcards.
- Quiz generation.
- Document analysis.

Benchmark E2B first.

Make E4B an optional upgrade if actual device performance permits.

Do not assume physical RAM alone guarantees compatibility. Test CPU, GPU/NPU delegates, memory consumption, token generation speed and thermal behaviour.

## 3. SPEECH RECOGNITION

Primary engine:

whisper.cpp.

Repository:
https://github.com/ggml-org/whisper.cpp

Model:
Whisper Base multilingual.

Optional models:

- Whisper Tiny.
- Whisper Small.

Model repository:
https://huggingface.co/ggerganov/whisper.cpp

Integrate through native C++/JNI.

Requirements:

- Offline speech recognition.
- Multilingual support.
- Timestamp preservation.
- Chunked audio processing.
- Transcription progress.
- Cancellation and resumption.
- Language selection and detection.
- Transcript correction.
- Export to TXT, PDF and DOCX where supported.

Benchmark English, Swahili and relevant multilingual speech before declaring language support complete.

Keep Whisper separate from the language model. Transcription and text understanding are different operations.

## 4. LIVE TRANSCRIPTION OPTION

Investigate sherpa-onnx for optional streaming transcription.

Documentation:
https://k2-fsa.github.io/sherpa/onnx/android/

Use compatible models for:

- Streaming ASR.
- Voice activity detection.
- Speaker diarization.

Do not add this dependency until its performance and compatibility have been measured against Whisper.

## 5. LECTURE RECORDER

Build a professional iPhone-inspired recording interface.

Features:

- Start.
- Pause.
- Resume.
- Stop.
- Save.
- Recording waveform.
- Elapsed time.
- Recording title.
- Subject/category.
- Recording quality.
- Important-moment markers.
- Audio playback.
- Recording history.

CRITICAL:

Use a native Android foreground recording service.

Do not depend on the React screen remaining open.

Save audio in durable segments, with recoverable recording metadata.

Support two-hour and longer sessions.

Handle:

- Incoming calls.
- Microphone interruptions.
- Low storage.
- Battery optimization.
- Application backgrounding.
- Process termination.
- Device restart recovery where possible.

Do not lose an entire lecture because one segment fails.

## 6. AI LECTURE PROCESSING

After recording, create:

1. Original transcript.
2. Timestamped transcript.
3. Detailed lecture notes.
4. Executive summary.
5. Main concepts.
6. Important definitions.
7. Examples.
8. Revision questions.
9. Flashcards.
10. Practice examination.
11. PDF export.

Preserve the original transcript independently from AI-generated content.

Do not fabricate statements or claim uncertain speaker attribution as fact.

## 7. DOCUMENT SCANNER

Integrate Google ML Kit Document Scanner.

Documentation:
https://developers.google.com/ml-kit/vision/doc-scanner/android

Support:

- Automatic document detection.
- Manual cropping.
- Perspective correction.
- Multi-page scanning.
- Filters.
- Shadow removal where supported.
- Gallery import.
- PDF output.

Provide a clear first-use resource download state.

For OCR, integrate ML Kit Text Recognition.

Documentation:
https://developers.google.com/ml-kit/vision/text-recognition/v2/android

Consider bundling the Latin recognition model to support offline-first OCR after installation.

## 8. PDF STUDIO

Build a separate PDF generation and management engine.

Support:

- Text to PDF.
- Transcript to PDF.
- AI notes to PDF.
- Scanned images to PDF.
- Searchable PDFs.
- Merge.
- Split.
- Compression.
- Page numbering.
- Headers and footers.
- Watermarks.
- Document metadata.
- Professional templates.

Use a native or well-maintained PDF library.

Do not use an AI model for ordinary PDF rendering.

## 9. AI WRITING STUDIO

Provide:

- Summarize.
- Humanize.
- Rewrite.
- Simplify.
- Expand.
- Proofread.
- Explain.
- Generate outlines.
- Generate study notes.
- Convert into questions.
- Convert into flashcards.
- Convert into PDF.

Handle long documents by chunking with overlap and a structured summarization process.

Do not silently discard important sections.

Allow the user to edit AI output before exporting.

## 10. MODEL MANAGER

Create a dedicated model-management screen.

Display:

- Installed models.
- Model version.
- Model size.
- Download progress.
- Available storage.
- Runtime compatibility.
- Model status.
- Delete and update actions.
- Default model selection.

Never download several large models automatically without user consent.

Verify checksums and use resumable downloads where supported.

## 11. HYBRID AI

Support three operating modes:

LOCAL:
All processing remains on-device.

ONLINE:
User-authorized cloud provider integration.

AUTOMATIC:
Prefer local processing, offer cloud fallback when appropriate.

Do not embed secret API credentials in the APK.

Do not upload private recordings or documents without explicit consent.

Cloud failure must never disable offline features.

## 12. STORAGE AND DATABASE

SQLite remains the single source of truth for application metadata.

Add properly migrated tables for:

- ai_models
- ai_jobs
- recordings
- recording_segments
- transcripts
- transcript_segments
- documents
- document_pages
- generated_pdfs
- ai_summaries
- study_materials
- flashcards
- model_preferences

Store large binary assets in managed local file storage, not as unnecessarily large SQLite blobs.

Preserve existing database encryption and existing user records.

## 13. USER EXPERIENCE

Build MyAI Studio with a premium iPhone-inspired interface.

Use:

- Refined glassmorphism.
- Smooth animations.
- Clear typography.
- Elegant recording waveform.
- Native-feeling controls.
- Dark and light themes.
- Responsive layouts.
- Accessible controls.

Do not make it look like a generic AI chatbot.

The six main sections should be:

1. Recorder.
2. Scanner.
3. AI Assistant.
4. PDF Studio.
5. Study Centre.
6. My Library.

## 14. PERFORMANCE AND BATTERY

Implement:

- Lazy model loading.
- Memory-aware model selection.
- Background task scheduling.
- Model unloading.
- Inference cancellation.
- Thermal monitoring where available.
- Storage monitoring.
- Recording recovery.
- Battery-aware processing.

Never run a large LLM continuously in the background.

## 15. TESTING

Test actual Android hardware.

Measure:

- Model loading time.
- RAM consumption.
- Tokens per second.
- Whisper transcription speed.
- Audio processing accuracy.
- Two-hour recording stability.
- Battery consumption.
- Device temperature.
- PDF generation.
- OCR accuracy.
- Offline operation.

Test both clean installation and upgrades.

Do not break existing OTA functionality.

## 16. RELEASE

Preserve:

- Application ID.
- Signing identity.
- Existing SQLite database.
- Encryption keys.
- Existing features.
- Existing OTA infrastructure.

Build and install a release APK.

Verify the complete experience on a physical Android device.

Do not report success based only on a successful build.

## FINAL REQUIREMENT

MyLifeOS must become a genuinely useful offline-first AI productivity system, with downloadable intelligence, lecture recording, transcription, document scanning, AI writing and PDF generation.

All essential local features must work without a server.

Deliver a detailed implementation report, model compatibility results, test results and remaining limitations.

## 17. COMPLETE PROFESSIONAL OFFICE SUITE EXPANSION

MYLIFEOS — COMPLETE PROFESSIONAL OFFICE SUITE EXPANSION

Project: MyOffice + MyPDF + MySheets + MySlides + MyImage + MyAI Office

REPOSITORY:
https://github.com/DonBabu-ux/MY-LIFE-OSthr

IMPORTANT:

This is an EXISTING application with an established repository, architecture, file structure, database, Android project, OTA infrastructure and existing features.

You are extending the existing MyLifeOS application.

DO NOT create another project.

DO NOT replace the current architecture.

DO NOT remove existing modules.

DO NOT overwrite existing user data.

DO NOT replace the existing SQLite source of truth.

DO NOT break the current OTA implementation.

Your task is to introduce a comprehensive professional productivity and office ecosystem inspired by the capabilities of modern office applications such as WPS Office, while maintaining MyLifeOS's own identity, branding, interface and architecture.

The attached screenshot illustrates the premium feature categories that should inform this expansion.

Do not copy proprietary WPS source code, branding, assets or interface artwork.

Build original implementations.

PART 1 — CREATE THE MYOFFICE ECOSYSTEM

Introduce seven connected modules:

1. MyOffice.
2. MyPDF.
3. MySheets.
4. MySlides.
5. MyImage.
6. MyAI Office.
7. MyFiles.

These modules must share a common document-management and export infrastructure.

The user should be able to move between them without repeatedly importing and exporting files manually.

PART 2 — MYOFFICE: DOCUMENT EDITOR

Create a complete document editor.

Supported formats:

- DOCX.
- DOC where supported by the chosen engine.
- RTF.
- TXT.
- HTML.
- PDF export.

Features:

DOCUMENT CREATION:

- Blank document.
- Templates.
- Reports.
- Academic assignments.
- Business proposals.
- Letters.
- Meeting minutes.
- CVs.
- Cover letters.
- Invoices.

TEXT EDITING:

- Bold.
- Italic.
- Underline.
- Strikethrough.
- Font family.
- Font size.
- Font colour.
- Highlighting.
- Alignment.
- Line spacing.
- Paragraph spacing.
- Bulleted lists.
- Numbered lists.
- Indentation.
- Headings.
- Page breaks.

ADVANCED EDITING:

- Tables.
- Images.
- Hyperlinks.
- Headers.
- Footers.
- Page numbers.
- Footnotes.
- Table of contents.
- Watermarks.
- Margins.
- Page orientation.
- Find and replace.
- Undo and redo.
- Document statistics.

DOCUMENT MANAGEMENT:

- Automatic saving.
- Version history.
- Restore previous versions.
- Rename.
- Duplicate.
- Export.
- Share.
- Print.

Use a genuine document editing engine where practical.

Investigate ONLYOFFICE and Collabora integration, their mobile compatibility, distribution requirements and licensing.

Do not pretend to support full DOCX compatibility if the selected engine only supports a subset.

PART 3 — MYPDF: PROFESSIONAL PDF STUDIO

Implement a dedicated PDF workspace.

PDF READING:

- Smooth scrolling.
- Page thumbnails.
- Search.
- Bookmarks.
- Page navigation.
- Zoom.
- Dark reading mode.
- Reading progress.

PDF EDITING:

- Edit supported text objects.
- Add text.
- Add images.
- Add hyperlinks.
- Highlight.
- Underline.
- Strike through.
- Freehand drawing.
- Comments.
- Sticky notes.
- Stamps.
- Shapes.

PAGE MANAGEMENT:

- Merge PDFs.
- Split PDFs.
- Extract pages.
- Reorder pages.
- Rotate pages.
- Delete pages.
- Duplicate pages.
- Insert blank pages.
- Insert scanned pages.

PDF CONVERSION:

- PDF to DOCX.
- PDF to XLSX.
- PDF to PPTX.
- PDF to images.
- Images to PDF.
- DOCX to PDF.
- XLSX to PDF.
- PPTX to PDF.
- TXT to PDF.

PDF OPTIMIZATION:

- Compress.
- Reduce image resolution.
- Optimize embedded images.
- Remove unnecessary metadata.
- Preserve document readability.

SECURITY:

- Password-protected PDF creation.
- Encrypted document support.
- Permission handling.
- Signature annotations.
- Digital signature validation where supported.

FORMS:

- Fillable text fields.
- Checkboxes.
- Radio buttons.
- Dropdown fields.
- Date fields.
- Save completed forms.

SIGNATURES:

- Draw signature.
- Import signature image.
- Place signature.
- Resize and position.
- Save signed document.

Distinguish between a visual signature annotation and a cryptographically verifiable digital signature.

Do not falsely label an ordinary drawn signature as a verified digital certificate.

PART 4 — MYSHEETS: SPREADSHEET EDITOR

Build a spreadsheet workspace.

Support:

- XLSX.
- XLS where supported.
- CSV.
- Multiple worksheets.
- Rows and columns.
- Cell editing.
- Formula input.
- Cell formatting.
- Number formatting.
- Currency.
- Dates.
- Sorting.
- Filtering.
- Freeze panes.
- Conditional formatting.
- Charts.
- Tables.
- Data validation.

Implement common formulas:

SUM
AVERAGE
MIN
MAX
COUNT
COUNTA
IF
IFS
COUNTIF
SUMIF
VLOOKUP
XLOOKUP where supported
CONCAT
LEFT
RIGHT
MID
ROUND
TODAY
NOW

Do not manually implement a misleading formula engine.

Use a compatible spreadsheet engine.

AI FEATURES:

- Generate formulas from natural language.
- Explain formulas.
- Identify calculation errors.
- Summarize datasets.
- Generate charts.
- Identify unusual values.
- Create budget reports.

Create useful templates:

- Personal budget.
- Monthly expenses.
- Savings tracker.
- University marks tracker.
- Business income.
- Inventory.
- Invoice register.

PART 5 — MYSLIDES: PRESENTATION STUDIO

Implement:

- New presentation.
- Slide templates.
- Theme selection.
- Editable text.
- Shapes.
- Images.
- Charts.
- Tables.
- Backgrounds.
- Slide ordering.
- Duplicate slides.
- Delete slides.
- Speaker notes.
- Presentation mode.
- PDF export.
- PPTX export.

AI PRESENTATION GENERATOR:

Allow users to provide:

- Topic.
- Description.
- Number of slides.
- Target audience.
- Tone.
- Language.
- Presentation style.

The AI should generate:

1. Presentation outline.
2. Slide titles.
3. Slide content.
4. Suggested images.
5. Charts where appropriate.
6. Speaker notes.
7. Conclusion.

Convert the result into genuinely editable slides.

Allow users to transform lecture transcripts and documents into presentations.

PART 6 — MYIMAGE: PHOTO AND IMAGE STUDIO

Implement:

BASIC EDITING:

- Crop.
- Resize.
- Rotate.
- Flip.
- Brightness.
- Contrast.
- Saturation.
- Sharpness.
- Filters.
- Text overlays.

AI IMAGE FEATURES:

- Background removal.
- Object removal.
- Image enhancement.
- Image upscaling.
- Photo restoration.
- Blur reduction.
- Image cleanup.

Investigate suitable on-device models, including RMBG and Real-ESRGAN variants.

Benchmark actual Android memory and inference performance.

Do not download large image models automatically.

Allow users to download advanced models when required.

PART 7 — MYAI OFFICE

Create a shared AI intelligence layer accessible throughout MyOffice, MyPDF, MySheets and MySlides.

Use the existing MyLifeOS local AI architecture.

Primary local model:
Gemma 4 E2B Instruction Tuned, subject to verified Android runtime compatibility.

Runtime:
LiteRT-LM.

Optional cloud providers:
Provider-independent integration.

AI WRITER:

- Generate documents.
- Rewrite.
- Expand.
- Shorten.
- Humanize.
- Change tone.
- Correct grammar.
- Generate outlines.

AI SPELL CHECK:

- Spelling.
- Grammar.
- Punctuation.
- Sentence clarity.
- Suggestions.
- Accept/reject corrections.

AI TRANSLATOR:

- Translate text.
- Translate documents.
- Translate selected paragraphs.
- Preserve headings and formatting where possible.
- Preview original and translated text side by side.

Support offline translation through suitable downloadable models, with NLLB-200 distilled as an option to benchmark.

Do not claim that every language is supported by every offline model.

AI SUMMARIZER:

- Summarize documents.
- Summarize PDFs.
- Summarize reports.
- Summarize lecture notes.
- Extract key points.
- Generate action items.
- Generate revision notes.

CHAT WITH DOCUMENT:

- Ask questions about PDFs.
- Ask questions about DOCX files.
- Ask questions about lecture transcripts.
- Ask questions about spreadsheets.
- Ask questions about notes.

Implement local retrieval-augmented generation.

Extract text, split into meaningful chunks, index locally and retrieve relevant passages.

Answers should include source references, such as document name and page number where available.

Never fabricate document citations.

AI EXPLAIN:
Allow the user to select text and request:

- Explain simply.
- Give an example.
- Define terminology.
- Translate.
- Expand.
- Summarize.
- Create revision notes.

AI DOCUMENT GENERATOR:

Allow prompt-based generation of:

- Academic reports.
- Proposals.
- Letters.
- Business plans.
- CVs.
- Invoices.
- Meeting agendas.
- Project documentation.

Generate structured editable documents, not just plain text.

PART 8 — ADVANCED AI WORKFLOWS

Implement these integrated workflows:

WORKFLOW A: LECTURE TO STUDY PACKAGE

Audio recording
→ Whisper transcription
→ Transcript
→ Gemma summarization
→ Detailed notes
→ Flashcards
→ Quiz
→ PDF export.

WORKFLOW B: SCANNED DOCUMENT TO EDITABLE DOCUMENT

Camera scan
→ ML Kit document scanner
→ OCR
→ Text extraction
→ Formatting reconstruction
→ Editable DOCX or text
→ PDF export.

WORKFLOW C: PDF TO RESEARCH ASSISTANT

Import PDF
→ Extract text
→ Index content
→ Ask questions
→ Summarize
→ Extract references
→ Generate study notes.

WORKFLOW D: TEXT TO PROFESSIONAL DOCUMENT

Paste text
→ Grammar correction
→ Humanize
→ Format
→ Add title and sections
→ Generate PDF or DOCX.

WORKFLOW E: DOCUMENT TO PRESENTATION

Import document
→ Analyze content
→ Generate slide outline
→ Create editable slides
→ Export PPTX.

WORKFLOW F: SPREADSHEET TO INSIGHTS

Import XLSX
→ Analyze data
→ Generate formulas
→ Create charts
→ Summarize results
→ Export report.

PART 9 — MODEL AND ENGINE MANAGER

Implement a central model manager.

Display:

- Installed models.
- Downloadable models.
- Runtime requirements.
- File sizes.
- Download progress.
- Verification status.
- Model versions.
- Storage consumption.
- Memory requirements.
- Model compatibility.
- Last used.
- Delete.
- Update.
- Set default.

Models must be independently downloadable.

Use checksums and resumable downloads.

Never bundle multiple large model weights inside the base APK.

Allow model downloads over Wi-Fi by default, with user-controlled mobile-data downloads.

PART 10 — MYFILES

Create a unified local document library.

Categories:

- Documents.
- PDFs.
- Spreadsheets.
- Presentations.
- Images.
- Audio.
- Transcripts.
- AI-generated documents.
- Scanned documents.

Features:

- Search.
- Sort.
- Filter.
- Favourites.
- Recent files.
- Folders.
- Rename.
- Duplicate.
- Move.
- Delete.
- Trash.
- Restore.
- Share.
- File information.
- Storage usage.

Support opening files in their corresponding MyLifeOS modules.

PART 11 — LICENSING AND DEPENDENCY COMPLIANCE

Before adding dependencies, inspect:

- Commercial use rights.
- Redistribution rights.
- Android distribution restrictions.
- Model licences.
- Native library licences.
- Runtime licences.
- Attribution requirements.
- Patent restrictions where relevant.

Produce:

THIRD_PARTY_NOTICES.md

MODEL_LICENSES.md

DEPENDENCIES.md

Do not ship a model or SDK merely because its weights or source code can be downloaded.

Do not copy proprietary WPS features' implementations or branding.

PART 12 — UI AND EXPERIENCE

Create a premium iPhone-inspired interface with sophisticated glassmorphism.

Requirements:

- Consistent navigation.
- Professional typography.
- Refined translucent panels.
- Elegant document toolbars.
- Smooth animations.
- Contextual action menus.
- Responsive layouts.
- Dark and light themes.
- Native-feeling file pickers.
- Accessible controls.

Do not duplicate existing application navigation.

Use the established MyLifeOS navigation conventions.

Create a unified Office home screen showing:

- Recent documents.
- Quick actions.
- AI tools.
- Storage.
- Favourites.
- Recently generated files.
- Recommended templates.

PART 13 — DATABASE AND STORAGE

SQLite remains the source of truth for application metadata.

Design safe migrations for:

- office_documents
- document_versions
- document_folders
- pdf_annotations
- pdf_signatures
- spreadsheets
- spreadsheet_sheets
- presentations
- presentation_slides
- ai_document_jobs
- ai_translation_jobs
- document_embeddings
- file_favourites
- file_metadata

Large documents, images, recordings and model weights should be stored as files, not unnecessarily as SQLite blobs.

Use transactional migrations.

Protect existing database encryption.

Do not remove existing tables.

Implement file/database consistency checks and recovery.

PART 14 — PERFORMANCE

The application must remain responsive on Android devices with limited resources.

Requirements:

- Lazy loading.
- Background processing.
- Memory-aware model selection.
- Document pagination.
- Large-file streaming.
- Image caching.
- PDF rendering optimization.
- Task cancellation.
- Battery-aware processing.
- Storage monitoring.

Do not run all models simultaneously.

Do not load the language model merely because the Office home screen opens.

PART 15 — TESTING AND ACCEPTANCE

Test actual devices.

Test:

- DOCX import and export.
- Formatting preservation.
- PDF text extraction.
- PDF page editing.
- PDF merge and split.
- PDF compression.
- OCR.
- Spreadsheet formulas.
- XLSX import and export.
- PPTX creation.
- AI summarization.
- AI translation.
- Document chat.
- Offline operation.
- Large document handling.
- Low storage.
- Model download interruptions.
- Application restart.
- Existing database preservation.

Test with real-world files containing:

- Tables.
- Images.
- Headers.
- Footers.
- Multiple pages.
- Charts.
- Different fonts.
- Mixed formatting.

Do not declare compatibility based on a blank test document.

PART 16 — DEPLOYMENT

Preserve:

- Existing package ID.
- Signing identity.
- OTA system.
- Existing database.
- Existing encryption.
- Existing modules.

Increment the version appropriately.

Build and install a release APK.

Test the installed application on the physical Android device.

Do not push incomplete or broken code.

Run the complete regression suite before committing.

Provide a final report showing:

1. Modules implemented.
2. Libraries and engines selected.
3. AI models supported.
4. Licensing review.
5. Database migrations.
6. Offline capabilities.
7. Device test results.
8. Known limitations.
9. Build and release status.
10. Git commit and push status.

FINAL OBJECTIVE:

Transform MyLifeOS into a comprehensive personal productivity ecosystem combining AI, office editing, PDF management, spreadsheets, presentations, document scanning, photo tools and local file management.

The result must be genuinely functional, offline-first, modular, secure and maintainable.

Do not sacrifice existing MyLifeOS functionality to achieve the expansion.
