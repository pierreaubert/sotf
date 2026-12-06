package org.spinorama.sotf;

import android.annotation.SuppressLint;
import android.app.Activity;
import android.app.Notification;
import android.app.NotificationChannel;
import android.app.NotificationManager;
import android.app.PendingIntent;
import android.app.Service;
import android.content.BroadcastReceiver;
import android.content.Context;
import android.content.Intent;
import android.content.IntentFilter;
import android.media.AudioAttributes;
import android.media.AudioFocusRequest;
import android.media.AudioManager;
import android.media.MediaMetadata;
import android.media.session.MediaSession;
import android.media.session.PlaybackState;
import android.os.Build;
import android.os.Handler;
import android.os.IBinder;
import android.os.Looper;
import android.os.SystemClock;
import java.lang.ref.WeakReference;

/** Keeps the native player audible in the background while it owns media focus. */
public final class PlaybackService extends Service {
    private static final String CHANNEL = "playback";
    private static final String PAUSE = "org.spinorama.sotf.PAUSE";
    private static Focus active;
    private static PlaybackService running;
    private static WeakReference<Activity> currentActivity = new WeakReference<>(null);
    private MediaSession session;
    private Notification.Builder notification;
    private MediaMetadata metadata;
    private PlaybackState transport;

    private static native void nativeFocusChanged(int change);

    private static final class Focus implements AudioManager.OnAudioFocusChangeListener {
        final Context context;
        final AudioManager manager;
        final AudioFocusRequest request;
        boolean granted;
        boolean permanentLoss;
        boolean abandoned;

        Focus(Context activity) {
            context = activity.getApplicationContext();
            manager = context.getSystemService(AudioManager.class);
            request = new AudioFocusRequest.Builder(AudioManager.AUDIOFOCUS_GAIN)
                    .setAudioAttributes(new AudioAttributes.Builder()
                            .setUsage(AudioAttributes.USAGE_MEDIA)
                            .setContentType(AudioAttributes.CONTENT_TYPE_MUSIC).build())
                    .setWillPauseWhenDucked(true)
                    .setOnAudioFocusChangeListener(this, new Handler(Looper.getMainLooper()))
                    .build();
        }

        @Override public void onAudioFocusChange(int change) {
            synchronized (PlaybackService.class) {
                if (active != this) return;
                granted = change == AudioManager.AUDIOFOCUS_GAIN;
                permanentLoss = change == AudioManager.AUDIOFOCUS_LOSS;
                nativeFocusChanged(change);
                if (change == AudioManager.AUDIOFOCUS_LOSS) abandonFocus(context);
            }
        }
    }

    static synchronized void registerActivity(Activity activity) {
        currentActivity = new WeakReference<>(activity);
    }

    static synchronized void unregisterActivity(Activity activity) {
        if (currentActivity.get() == activity) currentActivity.clear();
    }

    static synchronized boolean requestFocus(boolean allowNew) {
        if (active != null && active.granted) return true;
        if (!allowNew) return false;
        if (active != null && (!active.permanentLoss || !abandonFocus(active.context))) return false;
        Activity activity = currentActivity.get();
        if (activity == null || activity.isFinishing() || activity.isDestroyed()) return false;
        Context context = activity.getApplicationContext();
        Focus focus = new Focus(activity);
        if (focus.manager.requestAudioFocus(focus.request) != AudioManager.AUDIOFOCUS_REQUEST_GRANTED) {
            return false;
        }
        active = focus;
        focus.granted = true;
        try {
            context.startForegroundService(new Intent(context, PlaybackService.class));
        } catch (RuntimeException error) {
            abandonFocus(context);
            throw error;
        }
        nativeFocusChanged(AudioManager.AUDIOFOCUS_GAIN);
        return true;
    }

    static synchronized boolean abandonFocus(Context context) {
        Focus focus = active;
        if (focus != null) {
            if (!focus.abandoned) {
                if (focus.manager.abandonAudioFocusRequest(focus.request)
                        != AudioManager.AUDIOFOCUS_REQUEST_GRANTED) return false;
                focus.abandoned = true;
            }
            focus.granted = false;
            focus.permanentLoss = true;
        }
        if (running != null) context.stopService(new Intent(context, PlaybackService.class));
        active = null;
        return true;
    }

    static synchronized boolean abandonFocusFromNative() {
        return active == null || abandonFocus(active.context);
    }

    static synchronized void updateSession(String title, String artist, String album,
            long duration, long position, boolean playing) {
        if (running != null) running.publish(title, artist, album, duration, position, playing);
    }

    // MediaStyle notifications attached to an active media session are exempt on API 33+.
    @SuppressLint("NotificationPermission")
    private void publish(String title, String artist, String album, long duration,
            long position, boolean playing) {
        if (title.isEmpty()) title = getString(R.string.app_name);
        boolean changed = metadata == null || !title.equals(metadata.getString(MediaMetadata.METADATA_KEY_TITLE))
                || !artist.equals(metadata.getString(MediaMetadata.METADATA_KEY_ARTIST))
                || !album.equals(metadata.getString(MediaMetadata.METADATA_KEY_ALBUM))
                || duration != metadata.getLong(MediaMetadata.METADATA_KEY_DURATION);
        if (changed) {
            metadata = new MediaMetadata.Builder().putString(MediaMetadata.METADATA_KEY_TITLE, title)
                    .putString(MediaMetadata.METADATA_KEY_ARTIST, artist)
                    .putString(MediaMetadata.METADATA_KEY_ALBUM, album)
                    .putLong(MediaMetadata.METADATA_KEY_DURATION, duration).build();
            session.setMetadata(metadata);
            getSystemService(NotificationManager.class).notify(1,
                    notification.setContentTitle(title).setContentText(artist).build());
        }
        int state = playing ? PlaybackState.STATE_PLAYING : PlaybackState.STATE_PAUSED;
        long now = SystemClock.elapsedRealtime();
        if (!changed && transport != null && transport.getState() == state) {
            long expected = transport.getPosition() + (playing ? now - transport.getLastPositionUpdateTime() : 0);
            if (Math.abs(expected - position) < 1500) return;
        }
        transport = new PlaybackState.Builder().setActions(PlaybackState.ACTION_PAUSE)
                .setState(state, position, playing ? 1.0f : 0.0f, now).build();
        session.setPlaybackState(transport);
    }

    private final BroadcastReceiver routeChanges = new BroadcastReceiver() {
        @Override public void onReceive(Context context, Intent intent) {
            if (AudioManager.ACTION_AUDIO_BECOMING_NOISY.equals(intent.getAction())) interrupt();
        }
    };

    private static synchronized void interrupt() {
        if (active != null) active.onAudioFocusChange(AudioManager.AUDIOFOCUS_LOSS);
    }

    @Override public void onCreate() {
        super.onCreate();
        getSystemService(NotificationManager.class).createNotificationChannel(
                new NotificationChannel(CHANNEL, getString(R.string.playback_channel),
                        NotificationManager.IMPORTANCE_LOW));
        Intent open = getPackageManager().getLaunchIntentForPackage(getPackageName());
        PendingIntent openPlayer = PendingIntent.getActivity(this, 0, open, PendingIntent.FLAG_IMMUTABLE);
        PendingIntent pause = PendingIntent.getService(this, 0,
                new Intent(this, PlaybackService.class).setAction(PAUSE), PendingIntent.FLAG_IMMUTABLE);
        session = new MediaSession(this, "SOTF player");
        session.setSessionActivity(openPlayer);
        session.setCallback(new MediaSession.Callback() {
            @Override public void onPause() { interrupt(); }
            @Override public void onStop() { interrupt(); }
        });
        session.setActive(true);
        notification = new Notification.Builder(this, CHANNEL)
                .setSmallIcon(android.R.drawable.ic_media_play)
                .setContentTitle(getString(R.string.app_name))
                .setContentText(getString(R.string.playback_channel))
                .setContentIntent(openPlayer)
                .setOngoing(true)
                .addAction(android.R.drawable.ic_media_pause, getString(R.string.pause), pause)
                .setStyle(new Notification.MediaStyle().setMediaSession(session.getSessionToken())
                        .setShowActionsInCompactView(0));
        startForeground(1, notification.build());
        IntentFilter filter = new IntentFilter(AudioManager.ACTION_AUDIO_BECOMING_NOISY);
        if (Build.VERSION.SDK_INT >= 33) registerReceiver(routeChanges, filter, RECEIVER_NOT_EXPORTED);
        else registerReceiver(routeChanges, filter);
        synchronized (PlaybackService.class) { running = this; }
    }

    @Override public int onStartCommand(Intent intent, int flags, int startId) {
        synchronized (PlaybackService.class) {
            if (intent != null && PAUSE.equals(intent.getAction())) interrupt();
            if (active == null) stopSelf(startId);
        }
        return START_NOT_STICKY;
    }

    @Override public void onDestroy() {
        unregisterReceiver(routeChanges);
        synchronized (PlaybackService.class) { running = null; }
        session.release();
        super.onDestroy();
    }

    @Override public IBinder onBind(Intent intent) { return null; }
}
