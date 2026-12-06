package org.spinorama.sotf;

import android.app.Activity;
import android.app.AlertDialog;
import android.app.ProgressDialog;
import android.content.ActivityNotFoundException;
import android.content.ClipData;
import android.content.ContentResolver;
import android.content.Context;
import android.content.Intent;
import android.database.Cursor;
import android.net.Uri;
import android.provider.DocumentsContract;
import android.provider.OpenableColumns;
import android.widget.Toast;
import dev.gpui.mobile.GpuiActivity;
import java.io.File;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.FileInputStream;
import java.io.OutputStream;
import java.util.ArrayList;
import java.util.List;
import java.util.UUID;
import java.util.concurrent.atomic.AtomicBoolean;

public class SotfActivity extends GpuiActivity {
    private static final int PICK_LIBRARY_FOLDER = 9142;
    private static final int PICK_LIBRARY_FILES = 9143;
    private static final int PICK_RESOURCE_FILE = 9144;
    private static final int CREATE_RESOURCE_FILE = 9145;
    private static final int PICK_RESOURCE_FOLDER = 9146;
    private static final Object LIBRARY_LOCK = new Object();
    private static String libraryResult;
    private static boolean libraryPending;
    private static long requestGeneration;
    private static int activeRequestCode;
    private static int activeRequestKind;
    private static Uri exportUri;
    private static File exportFile;
    private static File unclaimedImport;
    private static AtomicBoolean exportCancelled;
    private ProgressDialog importProgress;
    private volatile AtomicBoolean importCancelled;
    private volatile long ownedFileRequest;

    @Override
    protected void onCreate(android.os.Bundle state) {
        PlaybackService.registerActivity(this);
        super.onCreate(state);
    }

    @Override
    protected void onDestroy() {
        PlaybackService.unregisterActivity(this);
        abandonFileRequest(ownedFileRequest);
        if (importCancelled != null) importCancelled.set(true);
        if (importProgress != null) {
            try { importProgress.dismiss(); } catch (RuntimeException ignored) { }
        }
        super.onDestroy();
    }

    public void openExternalUrl(String url) {
        runOnUiThread(() -> {
            try {
                Uri uri = Uri.parse(url);
                String scheme = uri.getScheme();
                String host = uri.getHost();
                boolean loopback = "localhost".equalsIgnoreCase(host)
                        || "127.0.0.1".equals(host) || "::1".equals(host) || "[::1]".equals(host);
                if (host == null || host.isEmpty() || uri.getUserInfo() != null
                        || !("https".equalsIgnoreCase(scheme)
                        || ("http".equalsIgnoreCase(scheme) && loopback))) {
                    Toast.makeText(this, "Cannot open this link", Toast.LENGTH_LONG).show();
                    return;
                }
                Intent intent = new Intent(Intent.ACTION_VIEW, uri);
                intent.addCategory(Intent.CATEGORY_BROWSABLE);
                startActivity(intent);
            } catch (ActivityNotFoundException | SecurityException | IllegalArgumentException e) {
                Toast.makeText(this, "No app could open this link", Toast.LENGTH_LONG).show();
            }
        });
    }

    public static boolean requestPlaybackFocusFromService(boolean allowNew) {
        return PlaybackService.requestFocus(allowNew);
    }

    public static boolean abandonPlaybackFocusFromService() {
        return PlaybackService.abandonFocusFromNative();
    }

    public static void updatePlaybackSession(String title, String artist, String album,
            long duration, long position, boolean playing) {
        PlaybackService.updateSession(title, artist, album, duration, position, playing);
    }

    public long chooseMusicFolder() {
        final long token = beginFileRequest();
        ownedFileRequest = token;
        runOnUiThread(() -> {
            synchronized (LIBRARY_LOCK) {
                if (!libraryPending || token != requestGeneration) return;
            }
            try {
                AtomicBoolean selected = new AtomicBoolean();
                new AlertDialog.Builder(this)
                        .setTitle("Import music (copies files to this device)")
                        .setItems(new String[]{"Choose a folder", "Choose audio files"}, (dialog, choice) -> {
                            selected.set(true);
                            try {
                                Intent intent;
                                int request;
                                if (choice == 0) {
                                    intent = new Intent(Intent.ACTION_OPEN_DOCUMENT_TREE);
                                    request = PICK_LIBRARY_FOLDER;
                                } else {
                                    intent = new Intent(Intent.ACTION_OPEN_DOCUMENT);
                                    intent.addCategory(Intent.CATEGORY_OPENABLE);
                                    intent.setType("audio/*");
                                    intent.putExtra(Intent.EXTRA_ALLOW_MULTIPLE, true);
                                    request = PICK_LIBRARY_FILES;
                                }
                                intent.addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION);
                                startFilePicker(intent, request, token);
                            } catch (RuntimeException e) {
                                finishLibrary(token, "error:" + e);
                            }
                        })
                        .setOnDismissListener(dialog -> {
                            if (!selected.get()) finishLibrary(token, "cancelled");
                        })
                        .show();
            } catch (RuntimeException e) {
                finishLibrary(token, "error:" + e);
            }
        });
        return token;
    }

    public long chooseResourceFolder() {
        final long token = beginFileRequest();
        ownedFileRequest = token;
        runOnUiThread(() -> {
            synchronized (LIBRARY_LOCK) {
                if (!libraryPending || token != requestGeneration) return;
            }
            try {
                Intent intent = new Intent(Intent.ACTION_OPEN_DOCUMENT_TREE);
                intent.addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION);
                startFilePicker(intent, PICK_RESOURCE_FOLDER, token);
            } catch (RuntimeException e) {
                finishLibrary(token, "error:" + e);
            }
        });
        return token;
    }

    public long chooseResourceFile() {
        final long token = beginFileRequest();
        ownedFileRequest = token;
        runOnUiThread(() -> {
            synchronized (LIBRARY_LOCK) {
                if (!libraryPending || token != requestGeneration) return;
            }
            try {
                Intent intent = new Intent(Intent.ACTION_OPEN_DOCUMENT);
                intent.addCategory(Intent.CATEGORY_OPENABLE);
                intent.setType("*/*");
                intent.addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION);
                startFilePicker(intent, PICK_RESOURCE_FILE, token);
            } catch (RuntimeException e) {
                finishLibrary(token, "error:" + e);
            }
        });
        return token;
    }

    public long chooseExportFile(String suggestedName) {
        final long token = beginFileRequest();
        ownedFileRequest = token;
        runOnUiThread(() -> {
            synchronized (LIBRARY_LOCK) {
                if (!libraryPending || token != requestGeneration) return;
            }
            try {
                Intent intent = new Intent(Intent.ACTION_CREATE_DOCUMENT);
                intent.addCategory(Intent.CATEGORY_OPENABLE);
                intent.setType("application/octet-stream");
                intent.putExtra(Intent.EXTRA_TITLE, suggestedName);
                intent.addFlags(Intent.FLAG_GRANT_WRITE_URI_PERMISSION);
                startFilePicker(intent, CREATE_RESOURCE_FILE, token);
            } catch (RuntimeException e) {
                finishLibrary(token, "error:" + e);
            }
        });
        return token;
    }

    public void publishExportFile() {
        final Uri uri;
        final File file;
        final long token;
        final AtomicBoolean cancelled = new AtomicBoolean();
        synchronized (LIBRARY_LOCK) {
            uri = exportUri;
            file = exportFile;
            token = requestGeneration;
            exportCancelled = cancelled;
            if (uri == null || file == null) throw new IllegalStateException("No export is pending");
        }
        Context context = getApplicationContext();
        new Thread(() -> {
            String result;
            try (InputStream input = new FileInputStream(file);
                 OutputStream output = context.getContentResolver().openOutputStream(uri, "wt")) {
                if (output == null) throw new IOException("Cannot open export destination");
                byte[] buffer = new byte[65536];
                int count;
                while ((count = input.read(buffer)) != -1) {
                    checkCancelled(cancelled);
                    output.write(buffer, 0, count);
                }
                checkCancelled(cancelled);
                result = "exported";
            } catch (Exception e) {
                result = "error:" + e;
            } finally {
                file.delete();
                synchronized (LIBRARY_LOCK) {
                    if (requestGeneration == token) {
                        exportUri = null;
                        exportFile = null;
                        exportCancelled = null;
                    }
                }
            }
            finishLibrary(token, result);
        }, "file-export").start();
    }

    public void cancelExportFile() {
        synchronized (LIBRARY_LOCK) {
            if (exportCancelled != null) exportCancelled.set(true);
            if (exportFile != null) exportFile.delete();
            exportFile = null;
            exportUri = null;
            libraryPending = false;
            libraryResult = null;
            requestGeneration++;
        }
    }

    public String takeMusicFolderResult(long token) {
        synchronized (LIBRARY_LOCK) {
            if (!libraryPending || token != requestGeneration) return "error:File request expired";
            String result = libraryResult;
            if (result != null) {
                libraryResult = null;
                unclaimedImport = null;
                if (!result.startsWith("ready:")) libraryPending = false;
            }
            return result;
        }
    }

    private static long beginFileRequest() {
        synchronized (LIBRARY_LOCK) {
            if (libraryPending) throw new IllegalStateException("A file operation is already in progress");
            libraryPending = true;
            libraryResult = null;
            return ++requestGeneration;
        }
    }

    private void startFilePicker(Intent intent, int kind, long token) {
        int code;
        synchronized (LIBRARY_LOCK) {
            if (!libraryPending || token != requestGeneration) return;
            code = (int) (token % 30000) + 1000;
            activeRequestCode = code;
            activeRequestKind = kind;
        }
        startActivityForResult(intent, code);
    }

    public long currentFileRequest() {
        synchronized (LIBRARY_LOCK) {
            if (!libraryPending) throw new IllegalStateException("No file operation is pending");
            return requestGeneration;
        }
    }

    public void abandonFileRequest(long token) {
        File abandoned;
        synchronized (LIBRARY_LOCK) {
            if (!libraryPending || token != requestGeneration) return;
            if (importCancelled != null) importCancelled.set(true);
            if (exportCancelled != null) exportCancelled.set(true);
            if (exportFile != null) exportFile.delete();
            exportFile = null;
            exportUri = null;
            abandoned = unclaimedImport;
            unclaimedImport = null;
            libraryPending = false;
            libraryResult = null;
            requestGeneration++;
        }
        if (abandoned != null) new Thread(() -> {
            if (!deleteTree(abandoned)) android.util.Log.w("SotfActivity", "Could not discard an abandoned import");
        }, "discard-import").start();
    }

    private static boolean finishImport(long token, File result, File root) {
        synchronized (LIBRARY_LOCK) {
            if (!libraryPending || token != requestGeneration) return false;
            unclaimedImport = root;
            libraryResult = "ok:" + result.getAbsolutePath();
            return true;
        }
    }

    private static boolean finishLibrary(long token, String result) {
        synchronized (LIBRARY_LOCK) {
            if (!libraryPending || token != requestGeneration) return false;
            libraryResult = result;
            return true;
        }
    }

    @Override
    protected void onActivityResult(int requestCode, int resultCode, Intent data) {
        super.onActivityResult(requestCode, resultCode, data);
        final long token;
        final int requestKind;
        synchronized (LIBRARY_LOCK) {
            if (!libraryPending || requestCode != activeRequestCode) return;
            token = requestGeneration;
            requestKind = activeRequestKind;
        }
        if (resultCode != Activity.RESULT_OK || data == null) {
            finishLibrary(token, "cancelled");
            return;
        }
        if (requestKind == CREATE_RESOURCE_FILE) {
            if (data.getData() == null) {
                finishLibrary(token, "error:No export destination was returned");
                return;
            }
            try {
                File file = File.createTempFile("sotf-export-", ".tmp", getCacheDir());
                synchronized (LIBRARY_LOCK) {
                    if (!libraryPending || token != requestGeneration) {
                        file.delete();
                        return;
                    }
                    exportUri = data.getData();
                    exportFile = file;
                }
                finishLibrary(token, "ready:" + file.getAbsolutePath());
            } catch (IOException e) {
                finishLibrary(token, "error:" + e);
            }
            return;
        }
        List<Uri> uris = new ArrayList<>();
        ClipData clip = data.getClipData();
        if (clip != null) {
            for (int i = 0; i < clip.getItemCount(); i++) {
                Uri uri = clip.getItemAt(i).getUri();
                if (uri != null) uris.add(uri);
            }
        } else if (data.getData() != null) {
            uris.add(data.getData());
        }
        if (uris.isEmpty()) {
            finishLibrary(token, "error:No documents were returned by the picker");
            return;
        }
        Context context = getApplicationContext();
        AtomicBoolean cancelled = new AtomicBoolean();
        ProgressDialog progress = new ProgressDialog(this);
        synchronized (LIBRARY_LOCK) {
            if (!libraryPending || token != requestGeneration) return;
            importProgress = progress;
            importCancelled = cancelled;
        }
        progress.setMessage("Importing files…");
        progress.setIndeterminate(true);
        progress.setButton(ProgressDialog.BUTTON_NEGATIVE, "Cancel", (dialog, which) -> cancelled.set(true));
        progress.setOnCancelListener(dialog -> cancelled.set(true));
        try {
            progress.show();
        } catch (RuntimeException e) {
            importProgress = null;
            importCancelled = null;
            finishLibrary(token, "error:Could not start import: " + e);
            return;
        }
        new Thread(() -> {
            try {
                importMusic(context, uris, requestKind == PICK_LIBRARY_FOLDER
                        || requestKind == PICK_RESOURCE_FOLDER,
                        requestKind == PICK_RESOURCE_FILE, cancelled, token);
            } finally {
                runOnUiThread(() -> {
                    try { progress.dismiss(); } catch (RuntimeException ignored) { }
                    if (importProgress == progress) {
                        importProgress = null;
                        importCancelled = null;
                    }
                });
            }
        }, "music-import").start();
    }

    private static void importMusic(Context context, List<Uri> uris, boolean folder, boolean resource,
                                    AtomicBoolean cancelled, long token) {
        File base = new File(context.getFilesDir(), "music-imports");
        File staging = new File(base, "." + UUID.randomUUID());
        File destination = new File(base, UUID.randomUUID().toString());
        try {
            if (!staging.mkdirs()) throw new IOException("Could not create import directory");
            ContentResolver resolver = context.getContentResolver();
            String resourceName = null;
            if (folder) {
                Uri tree = uris.get(0);
                copyChildren(resolver, tree, DocumentsContract.getTreeDocumentId(tree), staging, 0, cancelled);
            } else {
                for (Uri uri : uris) {
                    checkCancelled(cancelled);
                    String name;
                    try (Cursor cursor = resolver.query(uri, new String[]{OpenableColumns.DISPLAY_NAME},
                            null, null, null)) {
                        if (cursor == null || !cursor.moveToFirst()) {
                            throw new IOException("Cannot read document name");
                        }
                        name = cursor.getString(0);
                    }
                    copyDocument(resolver, uri, staging, name, cancelled);
                    resourceName = name;
                }
            }
            checkCancelled(cancelled);
            if (!staging.renameTo(destination)) throw new IOException("Could not finish music import");
            if (cancelled.get()) {
                finishLibrary(token, deleteTree(destination) ? "cancelled"
                        : "error:Could not remove cancelled import");
                return;
            }
            File result = resource ? new File(destination, resourceName) : destination;
            if (!finishImport(token, result, destination)) deleteTree(destination);
        } catch (Exception e) {
            boolean cleaned = deleteTree(staging);
            if (cancelled.get() && cleaned) {
                finishLibrary(token, "cancelled");
            } else {
                finishLibrary(token, "error:" + e + (cleaned ? "" : "; could not remove partial import"));
            }
        }
    }

    private static void copyChildren(ContentResolver resolver, Uri tree, String parentId,
                                     File directory, int depth, AtomicBoolean cancelled) throws IOException {
        if (depth > 64) throw new IOException("Folder nesting is too deep");
        Uri children = DocumentsContract.buildChildDocumentsUriUsingTree(tree, parentId);
        String[] columns = {DocumentsContract.Document.COLUMN_DOCUMENT_ID,
                DocumentsContract.Document.COLUMN_DISPLAY_NAME, DocumentsContract.Document.COLUMN_MIME_TYPE};
        try (Cursor cursor = resolver.query(children, columns, null, null, null)) {
            if (cursor == null) throw new IOException("Cannot read selected folder");
            while (cursor.moveToNext()) {
                checkCancelled(cancelled);
                String id = cursor.getString(0);
                String name = cursor.getString(1);
                String mime = cursor.getString(2);
                if (id == null) throw new IOException("Document has no ID");
                File target = safeTarget(directory, name);
                if (DocumentsContract.Document.MIME_TYPE_DIR.equals(mime)) {
                    if (!target.mkdir()) throw new IOException("Cannot create folder: " + name);
                    copyChildren(resolver, tree, id, target, depth + 1, cancelled);
                } else {
                    copyDocument(resolver, DocumentsContract.buildDocumentUriUsingTree(tree, id),
                            directory, name, cancelled);
                }
            }
        }
    }

    private static File safeTarget(File directory, String name) throws IOException {
        if (name == null || name.isEmpty() || name.equals(".") || name.equals("..")
                || name.indexOf('/') >= 0 || name.indexOf('\\') >= 0 || name.indexOf('\0') >= 0) {
            throw new IOException("Invalid document name in selection");
        }
        File target = new File(directory, name);
        if (target.exists()) throw new IOException("Duplicate document name: " + name);
        return target;
    }

    private static void checkCancelled(AtomicBoolean cancelled) throws IOException {
        if (cancelled.get()) throw new IOException("Import cancelled");
    }

    private static void copyDocument(ContentResolver resolver, Uri uri, File directory, String name,
                                     AtomicBoolean cancelled) throws IOException {
        File target = safeTarget(directory, name);
        try (InputStream input = resolver.openInputStream(uri)) {
            if (input == null) throw new IOException("Cannot open document: " + name);
            try (FileOutputStream output = new FileOutputStream(target)) {
                byte[] buffer = new byte[65536];
                int count;
                while ((count = input.read(buffer)) != -1) {
                    checkCancelled(cancelled);
                    output.write(buffer, 0, count);
                }
            }
        }
    }

    private static boolean deleteTree(File file) {
        if (!file.exists()) return true;
        boolean cleaned = true;
        File[] children = file.listFiles();
        if (children != null) {
            for (File child : children) cleaned &= deleteTree(child);
        } else if (file.isDirectory()) {
            cleaned = false;
        }
        return file.delete() && cleaned;
    }
}
