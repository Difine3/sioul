// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright © 2026 Aurélien Pierre

package com.aurelienpierre.sioul;

import java.io.File;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.util.HashMap;
import java.util.Map;

import org.json.JSONObject;

/**
 * Java's readers of Sioul's own files against a sealed profile (docs/android.md,
 * "Java's files"), on the JVM (android/jvm-checks/run.sh), with a stand-in for
 * Rust's door (Door.use) that keeps what it is given in memory, as a sealed
 * store keeps it out of reach of a path:
 * - Texts.rememberIn and Texts.askedIn go through the door alone: the answer
 *   read back whole, nothing written under the app's files folder, a file
 *   the door does not give read as none, the door's refusal as none;
 * - read from the sources: no Java file of Sioul's reaches the four folders
 *   by a path (no FileOutputStream, Files.readAllBytes or Files.write in
 *   Texts.java), each such file going through Door or Kept; main.cpp's two
 *   natives call Rust's door and wipe what Java handed.
 * The repository's root comes as the property sioul.root.
 */
public final class DoorCheck
{
    static int failed = 0;
    static int checked = 0;

    static void expect(String what, Object got, Object wanted)
    {
        checked++;
        if (!String.valueOf(got).equals(String.valueOf(wanted))) {
            failed++;
            System.out.println("FAIL " + what + ": " + got + " (expected " + wanted + ")");
        }
    }

    /** A sealed profile as Java meets it: files reached by their logical place, never on the disk. */
    static final class Sealed implements Door.Way
    {
        final Map<String, byte[]> kept = new HashMap<>();
        final String root;
        boolean refuse;

        Sealed(File files)
        {
            root = files.getAbsolutePath() + "/";
        }

        @Override
        public byte[] read(String path)
        {
            if (refuse || !path.startsWith(root))
                return null;
            byte[] bytes = kept.get(path.substring(root.length()));
            return bytes == null ? null : bytes.clone();
        }

        @Override
        public boolean write(String path, byte[] bytes)
        {
            if (refuse || !path.startsWith(root))
                return false;
            kept.put(path.substring(root.length()), bytes.clone());
            return true;
        }
    }

    static int filesUnder(File folder)
    {
        File[] entries = folder.listFiles();
        int count = 0;
        for (File entry : entries == null ? new File[0] : entries)
            count += entry.isDirectory() ? filesUnder(entry) : 1;
        return count;
    }

    static String read(String root, String path) throws Exception
    {
        return new String(Files.readAllBytes(new File(root, path).toPath()), StandardCharsets.UTF_8);
    }

    public static void main(String[] args) throws Exception
    {
        File files = Files.createTempDirectory("sioul-door-check").toFile();
        Sealed sealed = new Sealed(files);
        Door.use(sealed);
        try {
            expect("none asked yet", Texts.askedIn(null, files), null);
            expect("kept", Texts.rememberIn(null, files, 2, 3, 120, 1_700_000_000_000L), true);
            expect("kept at its logical place", sealed.kept.keySet(), "[state/sioul/texts/asked.json]");
            JSONObject asked = Texts.askedIn(null, files);
            expect("read back whole", asked == null ? null : asked.optInt("given") + "/" + asked.optInt("of") + " in " + asked.optLong("took") + " at " + asked.optLong("at"), "2/3 in 120 at 1700000000000");
            expect("nothing in clear under the files folder", filesUnder(files), 0);
            sealed.kept.put("state/sioul/texts/asked.json", "not json".getBytes(StandardCharsets.UTF_8));
            expect("a file that does not read: none", Texts.askedIn(null, files), null);
            sealed.refuse = true;
            expect("the door refusing: none", Texts.askedIn(null, files), null);
            expect("the door refusing a write: said not kept", Texts.rememberIn(null, files, 1, 1, 5, 1L), false);
            expect("the door refusing a write: nothing in clear instead", filesUnder(files), 0);
        } finally {
            Door.use(null);
            files.delete();
        }

        // Read from the sources.
        String root = System.getProperty("sioul.root");
        String java = "android/package/src/com/aurelienpierre/sioul/";
        String texts = read(root, java + "Texts.java");
        for (String call : new String[] { "FileOutputStream", "Files.readAllBytes", "Files.write", "FileInputStream" })
            expect("Texts.java reaches no file by its path: " + call, texts.contains(call), false);
        expect("Texts.part writes through the door", texts.contains("Door.write(context, new java.io.File(target), content)"), true);
        String main = read(root, "android/main.cpp");
        expect("main.cpp's door reads through Rust", main.contains("sioul_android_read(utf8(env, path).constData(), &bytes, &length)"), true);
        expect("main.cpp's door gives Rust's bytes back", main.contains("sioul_android_bytes_free(bytes, length);"), true);
        expect("main.cpp wipes what Java handed", main.contains("std::fill(copy.begin(), copy.end(), 0);"), true);

        System.out.println("DoorCheck: " + (checked - failed) + " of " + checked + " held");
        if (failed > 0)
            System.exit(1);
    }
}
