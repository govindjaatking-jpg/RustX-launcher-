package dev.horizon.android;

/** SAF result callback only. The native activity, UI and file operations stay Rust. */
public final class HorizonActivity extends android.app.NativeActivity {
    private static final int REQUEST_MOD_PERMISSIONS = 3;
    private static final int REQUEST_PICK_MUSIC = 4104;
    private static final String RELEASE_SIGNER =
            "b83e95a3ff2ff82509300f132506d61b1ca3572a61e80b8588f8be815f7b9b05";
    private boolean loaded;
    private boolean firstFrameShown;
    private java.io.File nativeLibrary;
    private volatile int preferredRefreshHz = 0;
    private volatile float targetRefreshRate = 0.0f;
    private android.view.SurfaceHolder surfaceHolder;
    private android.hardware.display.DisplayManager displayManager;
    private android.hardware.display.DisplayManager.DisplayListener displayListener;
    private android.hardware.input.InputManager inputManager;
    private android.hardware.input.InputManager.InputDeviceListener inputDeviceListener;

    private static volatile boolean sCancelFolderCopy = false;
    private static volatile int sCopyFilesDone = 0;
    private static volatile int sCopyFilesTotal = 0;
    private static volatile String sCopyCurrentFile = "";

    private static final Object sMusicLock = new Object();
    private static android.media.MediaPlayer sMusicPlayer = null;
    private static boolean sMusicPrepared = false;
    private static boolean sMusicPreparing = false;
    private static boolean sMusicPausedPending = false;
    private static boolean sMusicCompleted = false;
    private static long sMusicGen = 0L;
    private static float sMusicVolume = 0.85f;
    private static String sMusicError = "";
    private static android.media.AudioFocusRequest sMusicFocusRequest = null;
    private static final java.util.concurrent.ConcurrentLinkedQueue<String> sPickedMusic =
            new java.util.concurrent.ConcurrentLinkedQueue<>();

    private native void nativeDocumentResult(int request, int result, String uri);
    private native void nativeDisplayRotationChanged(int rotation);
    private native void nativeInputDevicesChanged();

    public static void cancelFolderCopy() {
        sCancelFolderCopy = true;
    }

    public static String getFolderCopyProgress() {
        return sCopyFilesDone + "|" + sCopyFilesTotal + "|" + (sCopyCurrentFile != null ? sCopyCurrentFile : "");
    }

    @Override protected void onCreate(android.os.Bundle savedInstanceState) {
        loadGame();
        super.onCreate(savedInstanceState);
        android.view.Window window = getWindow();
        if (window != null) {
            window.addFlags(android.view.WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
        }
        applyPerformanceMode(true);
        applyGameState(true);
        registerPlatformListeners();
        pushDisplayRotation();
        notifyInputDevicesChanged();
        applyHighRefreshRate(this, preferredRefreshHz);
    }

    private void loadGame() {
        if (loaded) {
            return;
        }
        loaded = true;
        java.io.File build = NativeMods.chosen(this, versionName());
        if (build != null) {
            try {
                android.system.Os.setenv("HORIZON_GAME_LIBRARY", build.getPath(), true);
                System.load(build.getPath());
                nativeLibrary = build;
                return;
            } catch (Throwable e) {
                NativeMods.setAside(
                        this,
                        "The native-mod build could not be loaded ("
                                + e.getClass().getSimpleName()
                                + "); starting without native mods.");
            }
        }
        try {
            android.system.Os.unsetenv("HORIZON_GAME_LIBRARY");
        } catch (android.system.ErrnoException ignored) {
        }
        System.loadLibrary("horizon_android");
    }

    public String versionName() {
        try {
            String v = getPackageManager().getPackageInfo(getPackageName(), 0).versionName;
            return v != null ? v : "";
        } catch (android.content.pm.PackageManager.NameNotFoundException e) {
            return "";
        }
    }

    @SuppressWarnings("deprecation")
    public boolean releaseBuild() {
        try {
            android.content.pm.Signature[] sigs =
                    getPackageManager()
                            .getPackageInfo(
                                    getPackageName(),
                                    android.content.pm.PackageManager.GET_SIGNATURES)
                            .signatures;
            if (sigs == null || sigs.length == 0) {
                return false;
            }
            byte[] digest =
                    java.security.MessageDigest.getInstance("SHA-256")
                            .digest(sigs[0].toByteArray());
            StringBuilder hex = new StringBuilder(digest.length * 2);
            for (byte b : digest) {
                hex.append(String.format("%02x", b & 0xff));
            }
            return RELEASE_SIGNER.equals(hex.toString());
        } catch (Exception e) {
            return false;
        }
    }

    public void firstFrame() {
        firstFrameShown = true;
        applyGameState(false);
        NativeMods.started(this);
        askModPermissions();
    }

    private void askModPermissions() {
        if (nativeLibrary == null) {
            return;
        }
        final java.util.Map<String, java.util.List<String>> wanted = NativeMods.permissions(nativeLibrary);
        if (wanted == null || wanted.isEmpty() || NativeMods.permissionsDeclined(nativeLibrary)) {
            return;
        }
        java.util.ArrayList<String> permList = new java.util.ArrayList<>();
        for (String key : wanted.keySet()) {
            if ("microphone".equalsIgnoreCase(key)) {
                permList.add(android.Manifest.permission.RECORD_AUDIO);
            }
        }
        if (permList.isEmpty()) {
            return;
        }
        final String[] permissions = permList.toArray(new String[0]);
        runOnUiThread(
                new Runnable() {
                    @Override
                    public void run() {
                        java.util.ArrayList<String> missing = new java.util.ArrayList<>();
                        for (String p : permissions) {
                            if (checkSelfPermission(p)
                                    != android.content.pm.PackageManager.PERMISSION_GRANTED) {
                                missing.add(p);
                            }
                        }
                        if (!missing.isEmpty()) {
                            requestPermissions(
                                    missing.toArray(new String[0]), REQUEST_MOD_PERMISSIONS);
                        }
                    }
                });
    }

    public void restart() {
        runOnUiThread(
                new Runnable() {
                    @Override
                    public void run() {
                        android.content.Intent launch =
                                getPackageManager().getLaunchIntentForPackage(getPackageName());
                        if (launch == null) {
                            launch =
                                    new android.content.Intent(
                                            HorizonActivity.this, HorizonActivity.class);
                        }
                        launch.addFlags(
                                android.content.Intent.FLAG_ACTIVITY_NEW_TASK
                                        | android.content.Intent.FLAG_ACTIVITY_CLEAR_TASK);
                        startActivity(launch);
                        Runtime.getRuntime().exit(0);
                    }
                });
    }

    @Override protected void onResume() {
        super.onResume();
        applyPerformanceMode(true);
        applyGameState(!firstFrameShown);
        pushDisplayRotation();
        notifyInputDevicesChanged();
        applyHighRefreshRate(this, preferredRefreshHz);
    }

    @Override protected void onPause() {
        applyPerformanceMode(false);
        super.onPause();
    }

    @Override protected void onDestroy() {
        musicReleaseLocked(getApplicationContext());
        unregisterPlatformListeners();
        surfaceHolder = null;
        super.onDestroy();
    }

    @Override public void onConfigurationChanged(android.content.res.Configuration newConfig) {
        super.onConfigurationChanged(newConfig);
        pushDisplayRotation();
    }

    @Override public void surfaceCreated(android.view.SurfaceHolder holder) {
        surfaceHolder = holder;
        super.surfaceCreated(holder);
        applySurfaceFrameRate(holder, targetRefreshRate);
    }

    @Override public void surfaceDestroyed(android.view.SurfaceHolder holder) {
        if (surfaceHolder == holder) {
            surfaceHolder = null;
        }
        super.surfaceDestroyed(holder);
    }

    @Override public void onWindowFocusChanged(boolean hasFocus) {
        super.onWindowFocusChanged(hasFocus);
        if (hasFocus) {
            applyPerformanceMode(true);
            pushDisplayRotation();
            applyHighRefreshRate(this, preferredRefreshHz);
        }
    }

    private android.view.Display resolveDisplay() {
        if (android.os.Build.VERSION.SDK_INT >= 30) {
            try {
                android.view.Display d = getDisplay();
                if (d != null) return d;
            } catch (Throwable ignored) {}
        }
        android.view.Window window = getWindow();
        if (window != null && window.getWindowManager() != null) {
            return window.getWindowManager().getDefaultDisplay();
        }
        return null;
    }

    private void pushDisplayRotation() {
        try {
            android.view.Display display = resolveDisplay();
            if (display != null) {
                nativeDisplayRotationChanged(display.getRotation());
            }
        } catch (UnsatisfiedLinkError ignored) {
        } catch (Throwable ignored) {}
    }

    private void notifyInputDevicesChanged() {
        try {
            nativeInputDevicesChanged();
        } catch (UnsatisfiedLinkError ignored) {
        } catch (Throwable ignored) {}
    }

    private void registerPlatformListeners() {
        android.os.Handler mainHandler = new android.os.Handler(android.os.Looper.getMainLooper());
        try {
            displayManager = (android.hardware.display.DisplayManager)
                    getSystemService(android.content.Context.DISPLAY_SERVICE);
            if (displayManager != null && displayListener == null) {
                displayListener = new android.hardware.display.DisplayManager.DisplayListener() {
                    @Override public void onDisplayAdded(int displayId) {}
                    @Override public void onDisplayRemoved(int displayId) {}
                    @Override public void onDisplayChanged(int displayId) {
                        pushDisplayRotation();
                    }
                };
                displayManager.registerDisplayListener(displayListener, mainHandler);
            }
        } catch (Throwable ignored) {}
        try {
            inputManager = (android.hardware.input.InputManager)
                    getSystemService(android.content.Context.INPUT_SERVICE);
            if (inputManager != null && inputDeviceListener == null) {
                inputDeviceListener = new android.hardware.input.InputManager.InputDeviceListener() {
                    @Override public void onInputDeviceAdded(int deviceId) {
                        notifyInputDevicesChanged();
                    }
                    @Override public void onInputDeviceRemoved(int deviceId) {
                        notifyInputDevicesChanged();
                    }
                    @Override public void onInputDeviceChanged(int deviceId) {
                        notifyInputDevicesChanged();
                    }
                };
                inputManager.registerInputDeviceListener(inputDeviceListener, mainHandler);
            }
        } catch (Throwable ignored) {}
    }

    private void unregisterPlatformListeners() {
        if (displayManager != null && displayListener != null) {
            try {
                displayManager.unregisterDisplayListener(displayListener);
            } catch (Throwable ignored) {}
            displayListener = null;
        }
        if (inputManager != null && inputDeviceListener != null) {
            try {
                inputManager.unregisterInputDeviceListener(inputDeviceListener);
            } catch (Throwable ignored) {}
            inputDeviceListener = null;
        }
    }

    private void applyPerformanceMode(final boolean enable) {
        runOnUiThread(new Runnable() {
            @Override public void run() {
                try {
                    android.view.Window window = getWindow();
                    if (window == null) return;
                    android.os.PowerManager pm = (android.os.PowerManager)
                            getSystemService(android.content.Context.POWER_SERVICE);
                    if (pm != null && pm.isSustainedPerformanceModeSupported()) {
                        window.setSustainedPerformanceMode(enable);
                    }
                } catch (Throwable ignored) {}
            }
        });
    }

    private void applyGameState(final boolean isLoading) {
        if (android.os.Build.VERSION.SDK_INT < 33) return;
        try {
            android.app.GameManager gm = getSystemService(android.app.GameManager.class);
            if (gm != null) {
                gm.setGameState(new android.app.GameState(
                        isLoading,
                        android.app.GameState.MODE_GAMEPLAY_INTERRUPTIBLE));
            }
        } catch (Throwable ignored) {}
    }

    private static void applySurfaceFrameRate(android.view.SurfaceHolder holder, float targetRate) {
        if (holder == null || targetRate <= 0.0f || android.os.Build.VERSION.SDK_INT < 30) return;
        try {
            android.view.Surface surface = holder.getSurface();
            if (surface == null || !surface.isValid()) return;
            if (android.os.Build.VERSION.SDK_INT >= 31) {
                surface.setFrameRate(
                        targetRate,
                        android.view.Surface.FRAME_RATE_COMPATIBILITY_DEFAULT,
                        android.view.Surface.CHANGE_FRAME_RATE_ONLY_IF_SEAMLESS);
            } else {
                surface.setFrameRate(
                        targetRate,
                        android.view.Surface.FRAME_RATE_COMPATIBILITY_DEFAULT);
            }
        } catch (Throwable ignored) {}
    }

    public static void applyHighRefreshRate(final android.app.Activity activity, final int preferredHz) {
        if (activity == null) return;
        if (activity instanceof HorizonActivity) {
            ((HorizonActivity) activity).preferredRefreshHz = preferredHz;
        }
        activity.runOnUiThread(new Runnable() {
            @Override public void run() {
                try {
                    android.view.Window window = activity.getWindow();
                    if (window == null) return;
                    android.view.Display display = null;
                    if (activity instanceof HorizonActivity) {
                        display = ((HorizonActivity) activity).resolveDisplay();
                    }
                    if (display == null) {
                        display = window.getWindowManager().getDefaultDisplay();
                    }
                    if (display == null) return;
                    android.view.Display.Mode current = display.getMode();
                    android.view.Display.Mode[] modes = display.getSupportedModes();
                    android.view.Display.Mode best = current;
                    for (android.view.Display.Mode m : modes) {
                        if (current != null && (m.getPhysicalWidth() != current.getPhysicalWidth()
                                || m.getPhysicalHeight() != current.getPhysicalHeight())) {
                            continue;
                        }
                        if (preferredHz > 0 && Math.abs(m.getRefreshRate() - preferredHz) < 1.5f) {
                            best = m;
                            break;
                        }
                        if (best == null || m.getRefreshRate() > best.getRefreshRate()) {
                            best = m;
                        }
                    }
                    android.view.WindowManager.LayoutParams lp = window.getAttributes();
                    int targetModeId = lp.preferredDisplayModeId;
                    float targetRate = 0.0f;
                    if (best != null) {
                        targetModeId = best.getModeId();
                        targetRate = best.getRefreshRate();
                    } else if (preferredHz > 0) {
                        targetRate = (float) preferredHz;
                    }
                    if (lp.preferredDisplayModeId != targetModeId
                            || Math.abs(lp.preferredRefreshRate - targetRate) > 0.01f) {
                        lp.preferredDisplayModeId = targetModeId;
                        lp.preferredRefreshRate = targetRate;
                        window.setAttributes(lp);
                    }
                    if (activity instanceof HorizonActivity) {
                        HorizonActivity ha = (HorizonActivity) activity;
                        ha.targetRefreshRate = targetRate;
                        applySurfaceFrameRate(ha.surfaceHolder, targetRate);
                    }
                } catch (Throwable ignored) {}
            }
        });
    }

    @Override protected void onActivityResult(int request, int result, android.content.Intent data) {
        super.onActivityResult(request, result, data);
        if (request == REQUEST_PICK_MUSIC) {
            if (result == android.app.Activity.RESULT_OK && data != null) {
                try {
                    android.content.ClipData clip = data.getClipData();
                    if (clip != null && clip.getItemCount() > 0) {
                        for (int i = 0; i < clip.getItemCount(); i++) {
                            enqueuePickedAudio(clip.getItemAt(i).getUri(), data.getFlags());
                        }
                    } else if (data.getData() != null) {
                        enqueuePickedAudio(data.getData(), data.getFlags());
                    }
                } catch (Throwable err) {
                    android.util.Log.w("HorizonActivity", "Music picker failed", err);
                }
            }
            return;
        }
        if (request != 4101 && request != 4102 && request != 4103) return;
        try {
            android.net.Uri uri = (data == null) ? null : data.getData();
            if (result == -1 && uri != null && request == 4102) {
                try {
                    final int takeFlags = data.getFlags()
                            & (android.content.Intent.FLAG_GRANT_READ_URI_PERMISSION
                             | android.content.Intent.FLAG_GRANT_WRITE_URI_PERMISSION);
                    getContentResolver().takePersistableUriPermission(
                            uri,
                            takeFlags != 0 ? takeFlags : android.content.Intent.FLAG_GRANT_READ_URI_PERMISSION);
                } catch (Throwable ignored) {}
            }
            nativeDocumentResult(request, result, uri == null ? null : uri.toString());
        } catch (Throwable err) {
            android.util.Log.e("HorizonActivity", "onActivityResult failed", err);
            try {
                nativeDocumentResult(request, 0, null);
            } catch (Throwable ignored) {}
        }
    }

    public static String copyFolderTree(android.content.Context context, String treeUriString, String destDirPath) {
        sCancelFolderCopy = false;
        sCopyFilesDone = 0;
        sCopyFilesTotal = 0;
        sCopyCurrentFile = "Scanning folder...";
        try {
            if (context == null || treeUriString == null || destDirPath == null) {
                return "ERROR: Invalid folder import arguments";
            }
            android.net.Uri treeUri = android.net.Uri.parse(treeUriString);
            String treeDocId;
            try {
                treeDocId = android.provider.DocumentsContract.getTreeDocumentId(treeUri);
            } catch (Throwable e) {
                treeDocId = android.provider.DocumentsContract.getDocumentId(treeUri);
            }
            if (treeDocId == null || treeDocId.isEmpty()) {
                return "ERROR: Could not resolve selected folder ID";
            }

            String folderName = null;
            try {
                android.net.Uri docUri = android.provider.DocumentsContract.buildDocumentUriUsingTree(treeUri, treeDocId);
                try (android.database.Cursor c = context.getContentResolver().query(
                        docUri,
                        new String[]{android.provider.DocumentsContract.Document.COLUMN_DISPLAY_NAME},
                        null, null, null)) {
                    if (c != null && c.moveToFirst() && !c.isNull(0)) {
                        String name = c.getString(0);
                        if (name != null && !name.trim().isEmpty()) {
                            folderName = name.trim();
                        }
                    }
                }
            } catch (Throwable ignored) {}

            if (folderName == null || folderName.isEmpty()) {
                String fallback = treeDocId;
                int slash = Math.max(fallback.lastIndexOf('/'), fallback.lastIndexOf(':'));
                if (slash >= 0 && slash + 1 < fallback.length()) {
                    fallback = fallback.substring(slash + 1).trim();
                }
                folderName = fallback.isEmpty() ? "imported_world" : fallback;
            }

            folderName = folderName.replaceAll("[/\\\\:*?\"<>|\\p{Cntrl}]", "_").trim();
            if (folderName.isEmpty() || ".".equals(folderName) || "..".equals(folderName)) {
                folderName = "imported_world";
            }

            java.io.File baseDir = new java.io.File(destDirPath);
            if (!baseDir.exists()) {
                baseDir.mkdirs();
            }
            java.io.File destFolder = new java.io.File(baseDir, folderName);
            int suffix = 1;
            while (destFolder.exists()) {
                destFolder = new java.io.File(baseDir, folderName + " (" + suffix + ")");
                suffix++;
            }
            if (!destFolder.mkdirs() && !destFolder.exists()) {
                return "ERROR: Failed to create destination folder " + destFolder.getName();
            }

            int[] totalCounter = new int[]{0};
            countFolderFiles(context.getContentResolver(), treeUri, treeDocId, 0, totalCounter);
            sCopyFilesTotal = Math.max(totalCounter[0], 1);

            int[] fileCount = new int[]{0};
            copyFolderChildren(context.getContentResolver(), treeUri, treeDocId, destFolder, 0, fileCount);
            if (sCancelFolderCopy) {
                deleteRecursive(destFolder);
                return "ERROR: Import cancelled";
            }
            if (fileCount[0] == 0) {
                deleteRecursive(destFolder);
                return "ERROR: Selected folder was empty or required direct SAF stream";
            }
            return destFolder.getName();
        } catch (Throwable err) {
            android.util.Log.e("HorizonActivity", "copyFolderTree failed", err);
            String msg = err.getMessage();
            return "ERROR: " + (msg != null && !msg.isEmpty() ? msg : err.getClass().getSimpleName());
        }
    }

    private static void deleteRecursive(java.io.File f) {
        if (f == null || !f.exists()) return;
        if (f.isDirectory()) {
            java.io.File[] children = f.listFiles();
            if (children != null) {
                for (java.io.File c : children) {
                    deleteRecursive(c);
                }
            }
        }
        try { f.delete(); } catch (Throwable ignored) {}
    }

    private static void countFolderFiles(android.content.ContentResolver resolver,
            android.net.Uri treeUri, String parentDocId, int depth, int[] count) {
        if (sCancelFolderCopy || resolver == null || treeUri == null || parentDocId == null) return;
        if (depth > 20 || count[0] > 20000) return;
        android.net.Uri childrenUri;
        try {
            childrenUri = android.provider.DocumentsContract.buildChildDocumentsUriUsingTree(treeUri, parentDocId);
        } catch (Throwable e) {
            return;
        }
        String[] projection = new String[] {
            android.provider.DocumentsContract.Document.COLUMN_DOCUMENT_ID,
            android.provider.DocumentsContract.Document.COLUMN_MIME_TYPE
        };
        java.util.ArrayList<String> subDirs = new java.util.ArrayList<>();
        try (android.database.Cursor c = resolver.query(childrenUri, projection, null, null, null)) {
            if (c != null) {
                while (!sCancelFolderCopy && c.moveToNext()) {
                    String childId = c.isNull(0) ? null : c.getString(0);
                    String mime = c.isNull(1) ? "" : c.getString(1);
                    if (childId == null) continue;
                    if (android.provider.DocumentsContract.Document.MIME_TYPE_DIR.equals(mime)) {
                        subDirs.add(childId);
                    } else {
                        count[0]++;
                    }
                }
            }
        } catch (Throwable ignored) {}
        for (String subId : subDirs) {
            if (sCancelFolderCopy) return;
            countFolderFiles(resolver, treeUri, subId, depth + 1, count);
        }
    }

    private static void copyFolderChildren(android.content.ContentResolver resolver,
            android.net.Uri treeUri, String parentDocId, java.io.File destDir) {
        copyFolderChildren(resolver, treeUri, parentDocId, destDir, 0, new int[]{0});
    }

    private static void copyFolderChildren(android.content.ContentResolver resolver,
            android.net.Uri treeUri, String parentDocId, java.io.File destDir, int depth, int[] fileCount) {
        if (sCancelFolderCopy || resolver == null || treeUri == null || parentDocId == null || destDir == null) return;
        if (depth > 20 || fileCount[0] > 20000) return;
        if (!destDir.exists()) {
            destDir.mkdirs();
        }
        android.net.Uri childrenUri;
        try {
            childrenUri = android.provider.DocumentsContract.buildChildDocumentsUriUsingTree(treeUri, parentDocId);
        } catch (Throwable e) {
            android.util.Log.w("HorizonActivity", "Failed to build children URI for " + parentDocId, e);
            return;
        }
        String[] projection = new String[] {
            android.provider.DocumentsContract.Document.COLUMN_DOCUMENT_ID,
            android.provider.DocumentsContract.Document.COLUMN_DISPLAY_NAME,
            android.provider.DocumentsContract.Document.COLUMN_MIME_TYPE
        };
        java.util.ArrayList<String[]> entries = new java.util.ArrayList<>();
        try (android.database.Cursor c = resolver.query(childrenUri, projection, null, null, null)) {
            if (c != null) {
                while (!sCancelFolderCopy && c.moveToNext()) {
                    try {
                        String childDocId = c.isNull(0) ? null : c.getString(0);
                        String childName = c.isNull(1) ? null : c.getString(1);
                        String mimeType = c.isNull(2) ? null : c.getString(2);
                        if (childDocId != null && childName != null && !childName.isEmpty()) {
                            entries.add(new String[]{childDocId, childName, mimeType != null ? mimeType : ""});
                        }
                    } catch (Throwable rowErr) {
                        android.util.Log.w("HorizonActivity", "Skipped malformed cursor row", rowErr);
                    }
                }
            }
        } catch (Throwable queryErr) {
            android.util.Log.w("HorizonActivity", "Failed querying children for " + parentDocId, queryErr);
            return;
        }

        byte[] buffer = new byte[65536];
        for (String[] entry : entries) {
            if (sCancelFolderCopy) return;
            String childDocId = entry[0];
            String rawName = entry[1];
            String mimeType = entry[2];
            String childName = rawName.replaceAll("[/\\\\:*?\"<>|\\p{Cntrl}]", "_").trim();
            if (childName.isEmpty() || ".".equals(childName) || "..".equals(childName)) {
                continue;
            }
            boolean isDir = android.provider.DocumentsContract.Document.MIME_TYPE_DIR.equals(mimeType);
            if (isDir) {
                try {
                    java.io.File subDir = new java.io.File(destDir, childName);
                    if (!subDir.exists()) subDir.mkdirs();
                    copyFolderChildren(resolver, treeUri, childDocId, subDir, depth + 1, fileCount);
                } catch (Throwable dirErr) {
                    android.util.Log.w("HorizonActivity", "Failed copying subfolder " + childName, dirErr);
                }
            } else {
                if (++fileCount[0] > 20000) break;
                sCopyCurrentFile = childName;
                java.io.File targetFile = new java.io.File(destDir, childName);
                try {
                    android.net.Uri childUri = android.provider.DocumentsContract.buildDocumentUriUsingTree(treeUri, childDocId);
                    try (java.io.InputStream in = resolver.openInputStream(childUri)) {
                        if (in != null) {
                            try (java.io.FileOutputStream out = new java.io.FileOutputStream(targetFile)) {
                                int read;
                                while (!sCancelFolderCopy && (read = in.read(buffer)) != -1) {
                                    out.write(buffer, 0, read);
                                }
                                out.flush();
                            }
                        } else if ("session.lock".equalsIgnoreCase(childName) && !targetFile.exists()) {
                            new java.io.FileOutputStream(targetFile).close();
                        }
                    }
                } catch (Throwable fileErr) {
                    android.util.Log.w("HorizonActivity", "Skipped unreadable file " + childName, fileErr);
                }
                sCopyFilesDone = fileCount[0];
            }
        }
    }

    /**
     * Installs an APK from app-private storage via Android's PackageInstaller session API
     * (compatible with Android 9-15 / API 28-35) without blocking the UI thread.
     */
    @SuppressWarnings("deprecation")
    public static void installApk(android.content.Context context, final String apkFilePath) {
        if (context == null || apkFilePath == null || apkFilePath.isEmpty()) return;
        final android.content.Context appContext = context.getApplicationContext() != null
                ? context.getApplicationContext()
                : context;
        if (android.os.Build.VERSION.SDK_INT >= android.os.Build.VERSION_CODES.O) {
            try {
                if (!appContext.getPackageManager().canRequestPackageInstalls()) {
                    android.content.Intent perm = new android.content.Intent(
                            android.provider.Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES,
                            android.net.Uri.parse("package:" + appContext.getPackageName()));
                    perm.addFlags(android.content.Intent.FLAG_ACTIVITY_NEW_TASK);
                    appContext.startActivity(perm);
                    return;
                }
            } catch (Throwable err) {
                android.util.Log.w("HorizonActivity", "Failed checking unknown-sources permission", err);
            }
        }
        new Thread(new Runnable() {
            @Override
            public void run() {
                java.io.File file = new java.io.File(apkFilePath);
                if (!file.exists() || !file.isFile()) return;
                long fileSize = file.length();
                if (fileSize <= 0) return;

                android.content.pm.PackageInstaller.Session session = null;
                android.content.BroadcastReceiver receiver = null;
                boolean receiverRegistered = false;
                boolean committed = false;
                try {
                    android.content.pm.PackageInstaller installer =
                            appContext.getPackageManager().getPackageInstaller();
                    android.content.pm.PackageInstaller.SessionParams params =
                            new android.content.pm.PackageInstaller.SessionParams(
                                    android.content.pm.PackageInstaller.SessionParams.MODE_FULL_INSTALL);
                    params.setAppPackageName(appContext.getPackageName());
                    params.setSize(fileSize);
                    if (android.os.Build.VERSION.SDK_INT >= 31) {
                        params.setRequireUserAction(
                                android.content.pm.PackageInstaller.SessionParams.USER_ACTION_NOT_REQUIRED);
                    }
                    int sessionId = installer.createSession(params);
                    session = installer.openSession(sessionId);

                    try (java.io.InputStream in = new java.io.FileInputStream(file);
                         java.io.OutputStream out = session.openWrite("horizon_update.apk", 0, fileSize)) {
                        byte[] buf = new byte[65536];
                        int read;
                        while ((read = in.read(buf)) != -1) {
                            out.write(buf, 0, read);
                        }
                        session.fsync(out);
                    }

                    final String action = appContext.getPackageName() + ".ACTION_INSTALL_COMMIT_" + sessionId;
                    receiver = new android.content.BroadcastReceiver() {
                        @Override
                        public void onReceive(android.content.Context ctx, android.content.Intent intent) {
                            if (intent == null) return;
                            int status = intent.getIntExtra(
                                    android.content.pm.PackageInstaller.EXTRA_STATUS,
                                    android.content.pm.PackageInstaller.STATUS_FAILURE);
                            if (status == android.content.pm.PackageInstaller.STATUS_PENDING_USER_ACTION) {
                                android.content.Intent confirmIntent = android.os.Build.VERSION.SDK_INT >= 33
                                        ? intent.getParcelableExtra(
                                                android.content.Intent.EXTRA_INTENT,
                                                android.content.Intent.class)
                                        : (android.content.Intent) intent.getParcelableExtra(
                                                android.content.Intent.EXTRA_INTENT);
                                if (confirmIntent != null) {
                                    confirmIntent.addFlags(android.content.Intent.FLAG_ACTIVITY_NEW_TASK);
                                    try {
                                        appContext.startActivity(confirmIntent);
                                        return;
                                    } catch (Throwable err) {
                                        android.util.Log.e("HorizonActivity", "Failed to open install confirmation", err);
                                    }
                                }
                            } else if (status == android.content.pm.PackageInstaller.STATUS_SUCCESS) {
                                android.util.Log.i("HorizonActivity", "APK update installed successfully");
                            } else {
                                String msg = intent.getStringExtra(
                                        android.content.pm.PackageInstaller.EXTRA_STATUS_MESSAGE);
                                android.util.Log.w("HorizonActivity", "APK install status " + status + ": " + msg);
                            }
                            try {
                                appContext.unregisterReceiver(this);
                            } catch (Throwable ignored) {}
                        }
                    };
                    android.content.IntentFilter filter = new android.content.IntentFilter(action);
                    if (android.os.Build.VERSION.SDK_INT >= 33) {
                        appContext.registerReceiver(receiver, filter, android.content.Context.RECEIVER_NOT_EXPORTED);
                    } else {
                        appContext.registerReceiver(receiver, filter);
                    }
                    receiverRegistered = true;

                    android.content.Intent callbackIntent = new android.content.Intent(action);
                    callbackIntent.setPackage(appContext.getPackageName());
                    int pendingFlags = android.app.PendingIntent.FLAG_UPDATE_CURRENT;
                    if (android.os.Build.VERSION.SDK_INT >= 31) {
                        pendingFlags |= android.app.PendingIntent.FLAG_MUTABLE;
                    }
                    android.app.PendingIntent pendingIntent = android.app.PendingIntent.getBroadcast(
                            appContext, sessionId, callbackIntent, pendingFlags);
                    session.commit(pendingIntent.getIntentSender());
                    committed = true;
                } catch (Throwable error) {
                    android.util.Log.e("HorizonActivity", "Failed to launch package installer", error);
                    if (session != null && !committed) {
                        try {
                            session.abandon();
                        } catch (Throwable ignored) {}
                    }
                    if (receiverRegistered && receiver != null && !committed) {
                        try {
                            appContext.unregisterReceiver(receiver);
                        } catch (Throwable ignored) {}
                    }
                } finally {
                    if (session != null) {
                        try {
                            session.close();
                        } catch (Throwable ignored) {}
                    }
                }
            }
        }, "ApkInstaller").start();
    }

    private static String sanitizeMusicFilename(String raw) {
        String base = (raw == null || raw.trim().isEmpty()) ? "track.mp3" : raw.trim();
        int slash = Math.max(base.lastIndexOf('/'), base.lastIndexOf('\\'));
        if (slash >= 0 && slash + 1 < base.length()) {
            base = base.substring(slash + 1);
        }
        StringBuilder sb = new StringBuilder();
        for (int i = 0; i < base.length() && sb.length() < 64; i++) {
            char ch = base.charAt(i);
            if ((ch >= 'a' && ch <= 'z') || (ch >= 'A' && ch <= 'Z')
                    || (ch >= '0' && ch <= '9') || ch == '.' || ch == '_' || ch == '-') {
                sb.append(ch);
            } else {
                sb.append('_');
            }
        }
        String cleaned = sb.toString();
        if (cleaned.isEmpty() || cleaned.equals(".") || cleaned.equals("..")) {
            return "track.mp3";
        }
        return cleaned;
    }

    private void enqueuePickedAudio(final android.net.Uri uri, final int flags) {
        if (uri == null) return;
        final android.content.Context ctx = getApplicationContext() != null
                ? getApplicationContext()
                : this;
        try {
            int takeFlags = flags & android.content.Intent.FLAG_GRANT_READ_URI_PERMISSION;
            ctx.getContentResolver().takePersistableUriPermission(
                    uri,
                    takeFlags != 0 ? takeFlags : android.content.Intent.FLAG_GRANT_READ_URI_PERMISSION);
        } catch (Throwable ignored) {}

        String resolvedName = null;
        android.database.Cursor cur = null;
        try {
            cur = ctx.getContentResolver().query(
                    uri,
                    new String[]{android.provider.OpenableColumns.DISPLAY_NAME},
                    null, null, null);
            if (cur != null && cur.moveToFirst()) {
                resolvedName = cur.getString(0);
            }
        } catch (Throwable ignored) {
        } finally {
            if (cur != null) {
                try { cur.close(); } catch (Throwable ignored) {}
            }
        }
        if (resolvedName == null || resolvedName.trim().isEmpty()) {
            String last = uri.getLastPathSegment();
            resolvedName = (last != null && !last.trim().isEmpty()) ? last : "Audio Track";
        }
        final String displayName = resolvedName.replace('\t', ' ').replace('\n', ' ').replace('\r', ' ');

        // Open the InputStream synchronously while the temporary SAF grant from onActivityResult is
        // guaranteed alive, then copy into app-private files/vortex_music/ so MIUI/Android 11+ URI
        // permission expiration can never stop playback.
        java.io.InputStream opened = null;
        try {
            opened = getContentResolver().openInputStream(uri);
        } catch (Throwable ignored) {}
        if (opened == null) {
            try {
                opened = ctx.getContentResolver().openInputStream(uri);
            } catch (Throwable err) {
                android.util.Log.w("HorizonActivity", "openInputStream failed for picked audio", err);
            }
        }
        if (opened == null) {
            String uriStr = uri.toString().replace('\t', ' ').replace('\n', ' ').replace('\r', ' ');
            sPickedMusic.offer(uriStr + "\t" + displayName);
            return;
        }
        final java.io.InputStream stream = opened;
        new Thread(new Runnable() {
            @Override
            public void run() {
                java.io.File dest = null;
                boolean ok = false;
                try {
                    java.io.File dir = new java.io.File(ctx.getFilesDir(), "vortex_music");
                    if (!dir.exists()) {
                        dir.mkdirs();
                    }
                    String safe = sanitizeMusicFilename(displayName);
                    dest = new java.io.File(
                            dir,
                            System.currentTimeMillis() + "_" + (System.nanoTime() & 0xFFFFL) + "_" + safe);
                    long copied = 0L;
                    final long maxBytes = 250L * 1024L * 1024L;
                    byte[] buf = new byte[65536];
                    try (java.io.InputStream in = stream;
                         java.io.OutputStream out = new java.io.FileOutputStream(dest)) {
                        int n;
                        while ((n = in.read(buf)) != -1) {
                            copied += n;
                            if (copied > maxBytes) {
                                throw new java.io.IOException("Audio file exceeds 250 MB limit");
                            }
                            out.write(buf, 0, n);
                        }
                        out.flush();
                    }
                    if (copied > 0L) {
                        ok = true;
                        String localPath = dest.getAbsolutePath()
                                .replace('\t', ' ').replace('\n', ' ').replace('\r', ' ');
                        sPickedMusic.offer(localPath + "\t" + displayName);
                    } else {
                        synchronized (sMusicLock) {
                            sMusicError = "Selected audio file is empty.";
                        }
                    }
                } catch (Throwable err) {
                    android.util.Log.w("HorizonActivity", "Failed copying picked audio", err);
                    synchronized (sMusicLock) {
                        String msg = err.getMessage();
                        sMusicError = (msg != null && !msg.isEmpty())
                                ? "Could not import song: " + msg.replace('|', ' ')
                                : "Could not import selected audio file.";
                    }
                } finally {
                    try { stream.close(); } catch (Throwable ignored) {}
                    if (!ok && dest != null) {
                        try { dest.delete(); } catch (Throwable ignored) {}
                    }
                }
            }
        }, "VortexMusicCopy").start();
    }

    public void musicPickSongs() {
        runOnUiThread(new Runnable() {
            @Override
            public void run() {
                String[] mimeTypes = new String[]{
                        "audio/*",
                        "application/ogg",
                        "application/x-ogg",
                        "audio/mpeg",
                        "audio/mp4",
                        "audio/x-m4a",
                        "audio/flac",
                        "audio/x-wav",
                        "audio/wav",
                        "audio/ogg",
                        "audio/aac",
                        "audio/opus"
                };
                try {
                    android.content.Intent intent =
                            new android.content.Intent(android.content.Intent.ACTION_OPEN_DOCUMENT);
                    intent.addCategory(android.content.Intent.CATEGORY_OPENABLE);
                    intent.setType("audio/*");
                    intent.putExtra(android.content.Intent.EXTRA_MIME_TYPES, mimeTypes);
                    intent.putExtra(android.content.Intent.EXTRA_ALLOW_MULTIPLE, true);
                    intent.addFlags(android.content.Intent.FLAG_GRANT_READ_URI_PERMISSION
                            | android.content.Intent.FLAG_GRANT_PERSISTABLE_URI_PERMISSION);
                    startActivityForResult(intent, REQUEST_PICK_MUSIC);
                    return;
                } catch (Throwable ignored) {}
                try {
                    android.content.Intent fallback =
                            new android.content.Intent(android.content.Intent.ACTION_GET_CONTENT);
                    fallback.addCategory(android.content.Intent.CATEGORY_OPENABLE);
                    fallback.setType("audio/*");
                    fallback.putExtra(android.content.Intent.EXTRA_ALLOW_MULTIPLE, true);
                    fallback.addFlags(android.content.Intent.FLAG_GRANT_READ_URI_PERMISSION);
                    startActivityForResult(fallback, REQUEST_PICK_MUSIC);
                } catch (Throwable err) {
                    synchronized (sMusicLock) {
                        sMusicError = "No file picker found for audio files.";
                    }
                }
            }
        });
    }

    public String musicDrainPicked() {
        StringBuilder sb = new StringBuilder();
        String item;
        while ((item = sPickedMusic.poll()) != null) {
            if (sb.length() > 0) sb.append('\n');
            sb.append(item);
        }
        return sb.toString();
    }

    private static void musicRequestFocus(android.content.Context ctx) {
        if (ctx == null || android.os.Build.VERSION.SDK_INT < 26) return;
        try {
            android.media.AudioManager am = (android.media.AudioManager)
                    ctx.getSystemService(android.content.Context.AUDIO_SERVICE);
            if (am == null) return;
            android.media.AudioAttributes attrs = new android.media.AudioAttributes.Builder()
                    .setUsage(android.media.AudioAttributes.USAGE_MEDIA)
                    .setContentType(android.media.AudioAttributes.CONTENT_TYPE_MUSIC)
                    .build();
            android.media.AudioFocusRequest req =
                    new android.media.AudioFocusRequest.Builder(android.media.AudioManager.AUDIOFOCUS_GAIN)
                            .setAudioAttributes(attrs)
                            .setAcceptsDelayedFocusGain(false)
                            .setWillPauseWhenDucked(false)
                            .build();
            am.requestAudioFocus(req);
            sMusicFocusRequest = req;
        } catch (Throwable ignored) {}
    }

    private static void musicAbandonFocus(android.content.Context ctx) {
        if (ctx == null || sMusicFocusRequest == null || android.os.Build.VERSION.SDK_INT < 26) {
            sMusicFocusRequest = null;
            return;
        }
        try {
            android.media.AudioManager am = (android.media.AudioManager)
                    ctx.getSystemService(android.content.Context.AUDIO_SERVICE);
            if (am != null) {
                am.abandonAudioFocusRequest(sMusicFocusRequest);
            }
        } catch (Throwable ignored) {}
        sMusicFocusRequest = null;
    }

    private static void musicReleaseLocked() {
        musicReleaseLocked(null);
    }

    private static void musicReleaseLocked(android.content.Context ctx) {
        synchronized (sMusicLock) {
            sMusicGen++;
            sMusicPrepared = false;
            sMusicPreparing = false;
            sMusicPausedPending = false;
            sMusicCompleted = false;
            if (sMusicPlayer != null) {
                try { sMusicPlayer.stop(); } catch (Throwable ignored) {}
                try { sMusicPlayer.release(); } catch (Throwable ignored) {}
                sMusicPlayer = null;
            }
            if (ctx != null) {
                musicAbandonFocus(ctx);
            }
        }
    }

    private static void setPlayerDataSource(
            android.media.MediaPlayer mp,
            android.content.Context ctx,
            String uriStr) throws java.io.IOException {
        if (uriStr.startsWith("/") || uriStr.startsWith("file://")) {
            String path = uriStr.startsWith("file://")
                    ? android.net.Uri.parse(uriStr).getPath()
                    : uriStr;
            if (path == null || path.isEmpty()) {
                throw new java.io.FileNotFoundException("Empty audio path");
            }
            java.io.File file = new java.io.File(path);
            if (!file.isFile() || file.length() <= 0L) {
                throw new java.io.FileNotFoundException("Audio file not found — re-add this song");
            }
            try (java.io.FileInputStream fis = new java.io.FileInputStream(file)) {
                mp.setDataSource(fis.getFD());
            }
            return;
        }
        android.net.Uri uri = android.net.Uri.parse(uriStr);
        try (android.content.res.AssetFileDescriptor afd =
                     ctx.getContentResolver().openAssetFileDescriptor(uri, "r")) {
            if (afd != null) {
                if (afd.getDeclaredLength() < 0L) {
                    mp.setDataSource(afd.getFileDescriptor());
                } else {
                    mp.setDataSource(afd.getFileDescriptor(), afd.getStartOffset(), afd.getDeclaredLength());
                }
                return;
            }
        } catch (SecurityException sec) {
            throw sec;
        } catch (Throwable ignored) {
            try { mp.reset(); } catch (Throwable ignored2) {}
        }
        try (android.os.ParcelFileDescriptor pfd =
                     ctx.getContentResolver().openFileDescriptor(uri, "r")) {
            if (pfd != null) {
                mp.setDataSource(pfd.getFileDescriptor());
                return;
            }
        } catch (SecurityException sec) {
            throw sec;
        } catch (Throwable ignored) {
            try { mp.reset(); } catch (Throwable ignored2) {}
        }
        mp.setDataSource(ctx, uri);
    }

    public void musicPlay(final String uriStr) {
        if (uriStr == null || uriStr.isEmpty()) return;
        final android.content.Context ctx = getApplicationContext() != null
                ? getApplicationContext()
                : this;
        try {
            setVolumeControlStream(android.media.AudioManager.STREAM_MUSIC);
        } catch (Throwable ignored) {}
        final long gen;
        synchronized (sMusicLock) {
            musicReleaseLocked(ctx);
            sMusicError = "";
            sMusicPreparing = true;
            sMusicPausedPending = false;
            gen = sMusicGen;
        }
        new Thread(new Runnable() {
            @Override
            public void run() {
                android.media.MediaPlayer mp = null;
                try {
                    mp = new android.media.MediaPlayer();
                    final android.media.AudioAttributes attrs = new android.media.AudioAttributes.Builder()
                            .setUsage(android.media.AudioAttributes.USAGE_MEDIA)
                            .setContentType(android.media.AudioAttributes.CONTENT_TYPE_MUSIC)
                            .build();
                    mp.setAudioAttributes(attrs);
                    setPlayerDataSource(mp, ctx, uriStr);
                    mp.setAudioAttributes(attrs);
                    mp.setVolume(sMusicVolume, sMusicVolume);
                    mp.setOnCompletionListener(new android.media.MediaPlayer.OnCompletionListener() {
                        @Override
                        public void onCompletion(android.media.MediaPlayer player) {
                            synchronized (sMusicLock) {
                                if (sMusicPlayer == player) {
                                    sMusicCompleted = true;
                                }
                            }
                        }
                    });
                    mp.setOnErrorListener(new android.media.MediaPlayer.OnErrorListener() {
                        @Override
                        public boolean onError(android.media.MediaPlayer player, int what, int extra) {
                            synchronized (sMusicLock) {
                                if (sMusicPlayer == player) {
                                    sMusicPrepared = false;
                                    sMusicPreparing = false;
                                    sMusicError = "Could not play audio (code " + what + "/" + extra + ").";
                                }
                            }
                            return true;
                        }
                    });
                    mp.prepare();
                    synchronized (sMusicLock) {
                        if (sMusicGen != gen) {
                            try { mp.release(); } catch (Throwable ignored) {}
                            return;
                        }
                        sMusicPlayer = mp;
                        sMusicPrepared = true;
                        sMusicPreparing = false;
                        mp.setVolume(sMusicVolume, sMusicVolume);
                        if (!sMusicPausedPending) {
                            musicRequestFocus(ctx);
                            mp.start();
                        }
                    }
                } catch (Throwable err) {
                    android.util.Log.e("HorizonActivity", "musicPlay failed for " + uriStr, err);
                    if (mp != null) {
                        try { mp.release(); } catch (Throwable ignored) {}
                    }
                    String reason;
                    if (err instanceof SecurityException) {
                        reason = "Permission expired — remove and re-add this song.";
                    } else if (err instanceof java.io.FileNotFoundException) {
                        reason = "Song file missing — remove and re-add it.";
                    } else {
                        String raw = err.getMessage();
                        if (raw != null && !raw.trim().isEmpty()) {
                            String clean = raw.trim().replace('|', ' ').replace('\n', ' ');
                            if (clean.length() > 96) clean = clean.substring(0, 96);
                            reason = "Could not play audio: " + clean;
                        } else {
                            reason = "Unsupported or unreadable audio file (" + err.getClass().getSimpleName() + ").";
                        }
                    }
                    synchronized (sMusicLock) {
                        if (sMusicGen == gen) {
                            sMusicPrepared = false;
                            sMusicPreparing = false;
                            sMusicPausedPending = false;
                            sMusicPlayer = null;
                            sMusicError = reason;
                        }
                    }
                }
            }
        }, "VortexMusic").start();
    }

    public boolean musicTogglePause() {
        final android.content.Context ctx = getApplicationContext() != null
                ? getApplicationContext()
                : this;
        synchronized (sMusicLock) {
            if (sMusicPreparing && sMusicPlayer == null) {
                sMusicPausedPending = !sMusicPausedPending;
                return !sMusicPausedPending;
            }
            if (sMusicPlayer == null || !sMusicPrepared) return false;
            try {
                if (sMusicPlayer.isPlaying()) {
                    sMusicPlayer.pause();
                    return false;
                } else {
                    sMusicCompleted = false;
                    musicRequestFocus(ctx);
                    sMusicPlayer.start();
                    return true;
                }
            } catch (Throwable ignored) {
                return false;
            }
        }
    }

    public void musicStop() {
        musicReleaseLocked(getApplicationContext());
    }

    public void musicSeek(int posMs) {
        synchronized (sMusicLock) {
            if (sMusicPlayer == null || !sMusicPrepared) return;
            try {
                int dur = sMusicPlayer.getDuration();
                int target = Math.max(0, dur > 0 ? Math.min(posMs, dur) : posMs);
                sMusicPlayer.seekTo(target);
            } catch (Throwable ignored) {}
        }
    }

    public void musicSetVolume(float vol) {
        float clamped = Math.max(0.0f, Math.min(1.0f, vol));
        synchronized (sMusicLock) {
            sMusicVolume = clamped;
            if (sMusicPlayer != null) {
                try { sMusicPlayer.setVolume(clamped, clamped); } catch (Throwable ignored) {}
            }
        }
    }

    public String musicGetState() {
        synchronized (sMusicLock) {
            int playing = 0;
            int pos = 0;
            int dur = 0;
            if (sMusicPreparing && sMusicPlayer == null) {
                playing = sMusicPausedPending ? 0 : 1;
            } else if (sMusicPlayer != null && sMusicPrepared) {
                try {
                    playing = sMusicPlayer.isPlaying() ? 1 : 0;
                    pos = Math.max(0, sMusicPlayer.getCurrentPosition());
                    dur = Math.max(0, sMusicPlayer.getDuration());
                } catch (Throwable ignored) {}
            }
            int done = sMusicCompleted ? 1 : 0;
            sMusicCompleted = false;
            String err = sMusicError != null ? sMusicError.replace('|', ' ') : "";
            sMusicError = "";
            return playing + "|" + pos + "|" + dur + "|" + done + "|" + err;
        }
    }

    public void musicMediaKey(int keyCode) {
        try {
            android.media.AudioManager am = (android.media.AudioManager)
                    getSystemService(android.content.Context.AUDIO_SERVICE);
            if (am == null) return;
            long now = android.os.SystemClock.uptimeMillis();
            am.dispatchMediaKeyEvent(new android.view.KeyEvent(
                    now, now, android.view.KeyEvent.ACTION_DOWN, keyCode, 0));
            am.dispatchMediaKeyEvent(new android.view.KeyEvent(
                    now, now, android.view.KeyEvent.ACTION_UP, keyCode, 0));
        } catch (Throwable err) {
            android.util.Log.w("HorizonActivity", "dispatchMediaKeyEvent failed", err);
        }
    }

    public boolean musicOpenSpotify() {
        try {
            android.content.Intent launch =
                    getPackageManager().getLaunchIntentForPackage("com.spotify.music");
            if (launch != null) {
                launch.addFlags(android.content.Intent.FLAG_ACTIVITY_NEW_TASK);
                startActivity(launch);
                return true;
            }
        } catch (Throwable ignored) {}
        try {
            android.content.Intent web = new android.content.Intent(
                    android.content.Intent.ACTION_VIEW,
                    android.net.Uri.parse("https://open.spotify.com"));
            web.addFlags(android.content.Intent.FLAG_ACTIVITY_NEW_TASK);
            startActivity(web);
            return true;
        } catch (Throwable ignored) {
            return false;
        }
    }
}
