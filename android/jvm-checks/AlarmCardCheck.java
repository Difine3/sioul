// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright © 2026 Aurélien Pierre

package com.aurelienpierre.sioul;

import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.Paths;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/**
 * The system's next-alarm card (the clock in the shade and on the lock
 * screen) opens the phone's own alarms, never Sioul, on the JVM
 * (android/jvm-checks/run.sh): every alarm WakeAlarms gives Android
 * (AlarmManager.AlarmClockInfo) carries WakeAlarms.alarmsShown, which opens
 * AlarmClock.ACTION_SHOW_ALARMS when an app answers it and Sioul otherwise;
 * the manifest asks Android to see the apps that answer it (without that,
 * Android 11 and later would hide every clock app and Sioul would open).
 * Read from the sources: android.jar's Intent and AlarmClockInfo are stubs
 * that cannot be made here.
 */
public final class AlarmCardCheck
{
    static int failed = 0;
    static int checked = 0;

    static void expect(String what, boolean holds)
    {
        checked++;
        if (!holds) {
            failed++;
            System.out.println("FAIL " + what);
        }
    }

    /** The text with its comments taken out, so that only code is searched. */
    static String code(String text)
    {
        return text.replaceAll("(?s)/\\*.*?\\*/", "").replaceAll("(?m)//.*$", "");
    }

    public static void main(String[] args) throws IOException
    {
        Path root = Paths.get(System.getProperty("sioul.root"));
        Path sources = root.resolve(Paths.get("android", "package", "src", "com", "aurelienpierre", "sioul"));
        String wake = code(new String(Files.readAllBytes(sources.resolve("WakeAlarms.java")), StandardCharsets.UTF_8));
        Matcher given = Pattern.compile("new AlarmManager\\.AlarmClockInfo\\(\\s*\\w+\\s*,\\s*(\\w+)\\(context\\)\\s*\\)").matcher(wake);
        int alarms = 0;
        while (given.find()) {
            alarms++;
            expect("an alarm whose card opens " + given.group(1) + " rather than the system's alarms", given.group(1).equals("alarmsShown"));
        }
        expect("every AlarmClockInfo read (" + alarms + ")", alarms > 0 && alarms == wake.split("new AlarmManager\\.AlarmClockInfo\\(", -1).length - 1);
        int at = wake.indexOf("PendingIntent alarmsShown(Context context)");
        String body = at < 0 ? "" : wake.substring(at, wake.indexOf("\n    }\n", at));
        expect("alarmsShown asks for the system's alarms", body.contains("new Intent(AlarmClock.ACTION_SHOW_ALARMS)"));
        expect("alarmsShown falls back to Sioul when no app shows alarms", body.matches("(?s).*resolveActivity\\(context\\.getPackageManager\\(\\)\\)\\s*==\\s*null\\)\\s*return show\\(context\\);.*"));
        expect("alarmsShown's intent cannot be changed by another app", body.contains("PendingIntent.FLAG_IMMUTABLE"));
        String manifest = new String(Files.readAllBytes(root.resolve(Paths.get("android", "package", "AndroidManifest.xml"))), StandardCharsets.UTF_8);
        String queries = manifest.contains("<queries>") ? manifest.substring(manifest.indexOf("<queries>"), manifest.indexOf("</queries>")) : "";
        expect("the manifest lets Sioul see the clock apps", queries.contains("<action android:name=\"android.intent.action.SHOW_ALARMS\" />"));
        // A waking that comes while something rings rings its own ten minutes
        // (WakeRinger.RING_FOR_MS), never what is left of the ring before it:
        // the service and the bare ring both arm them again (review of the
        // batch of 3 December 2026, S3).
        String ringer = code(new String(Files.readAllBytes(sources.resolve("WakeRinger.java")), StandardCharsets.UTF_8));
        expect("the service arms a waking's ten minutes again when it comes while something rings",
               ringer.matches("(?s).*else if \\(!trial\\) \\{\\s*handler\\.removeCallbacks\\(enough\\);\\s*handler\\.postDelayed\\(enough, RING_FOR_MS\\);.*"));
        expect("the bare ring arms a waking's ten minutes again when it comes while it rings",
               ringer.matches("(?s).*if \\(bare != null\\) \\{\\s*if \\(!trial\\) \\{\\s*BARE\\.removeCallbacks\\(BARE_ENOUGH\\);\\s*BARE\\.postDelayed\\(BARE_ENOUGH, RING_FOR_MS\\);.*"));
        System.out.println("AlarmCardCheck: " + (checked - failed) + " of " + checked + " held");
        if (failed > 0)
            System.exit(1);
    }
}
