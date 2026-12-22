package io.github.slimeazar.oryzalab;

import android.app.NativeActivity;
import android.content.ClipData;
import android.content.ClipboardManager;
import android.content.Context;
import android.content.Intent;
import android.database.Cursor;
import android.graphics.Color;
import android.graphics.Insets;
import android.net.Uri;
import android.os.Build;
import android.os.Bundle;
import android.os.ParcelFileDescriptor;
import android.provider.OpenableColumns;
import android.text.InputType;
import android.view.KeyEvent;
import android.view.View;
import android.view.WindowInsets;
import android.view.WindowInsetsController;
import android.view.WindowManager;
import android.view.inputmethod.BaseInputConnection;
import android.view.inputmethod.EditorInfo;
import android.view.inputmethod.InputConnection;
import android.view.inputmethod.InputMethodManager;
import android.widget.FrameLayout;
import java.io.ByteArrayOutputStream;
import java.io.InputStream;
import java.net.HttpURLConnection;
import java.net.URL;
import java.util.concurrent.FutureTask;
import java.util.concurrent.TimeUnit;

/** Ventana de OryzaLab: el programa es la biblioteca en Rust; aquí solo está lo que Android pide hacer en Java. */
public class Principal extends NativeActivity {
    static {
        System.loadLibrary("oryzalab");
    }

    private native void nIniciar();
    private static native void nArchivo(int uso, String uri, String nombre);
    private static native void nTexto(String t);
    private static native void nTecla(int cual, int veces);
    private static native void nMargenes(int izq, int arr, int der, int aba);

    private Teclado teclado;

    @Override
    protected void onCreate(Bundle b) {
        nIniciar();
        super.onCreate(b);
        // El estado vive en la parte de Rust: no se restaura
        getWindow().setStatusBarColor(Color.TRANSPARENT);
        getWindow().setNavigationBarColor(Color.TRANSPARENT);
        if (Build.VERSION.SDK_INT >= 28) {
            WindowManager.LayoutParams p = getWindow().getAttributes();
            p.layoutInDisplayCutoutMode = WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_SHORT_EDGES;
            getWindow().setAttributes(p);
        }
        View raiz = getWindow().getDecorView();
        if (Build.VERSION.SDK_INT >= 30) {
            getWindow().setDecorFitsSystemWindows(false);
        } else {
            raiz.setSystemUiVisibility(View.SYSTEM_UI_FLAG_LAYOUT_STABLE | View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN | View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION);
        }
        raiz.setOnApplyWindowInsetsListener((v, in) -> {
            if (Build.VERSION.SDK_INT >= 30) {
                Insets s = in.getInsets(WindowInsets.Type.systemBars() | WindowInsets.Type.displayCutout() | WindowInsets.Type.ime());
                nMargenes(s.left, s.top, s.right, s.bottom);
            } else {
                nMargenes(in.getSystemWindowInsetLeft(), in.getSystemWindowInsetTop(), in.getSystemWindowInsetRight(), in.getSystemWindowInsetBottom());
            }
            return in;
        });
        teclado = new Teclado(this);
        addContentView(teclado, new FrameLayout.LayoutParams(1, 1));
    }

    @Override
    protected void onDestroy() {
        // La biblioteca no se puede volver a iniciar en el mismo proceso
        android.os.Process.killProcess(android.os.Process.myPid());
    }

    // ----- Archivos -----

    void abrir(int uso) {
        Intent i = new Intent(Intent.ACTION_OPEN_DOCUMENT).addCategory(Intent.CATEGORY_OPENABLE).setType("*/*");
        lanzar(i, uso);
    }

    void crear(int uso, String nombre) {
        Intent i = new Intent(Intent.ACTION_CREATE_DOCUMENT).addCategory(Intent.CATEGORY_OPENABLE);
        i.setType(nombre.endsWith(".txt") ? "text/plain" : "application/octet-stream");
        i.putExtra(Intent.EXTRA_TITLE, nombre);
        lanzar(i, uso);
    }

    private void lanzar(Intent i, int uso) {
        runOnUiThread(() -> {
            try {
                startActivityForResult(i, uso);
            } catch (Exception e) {
                android.util.Log.e("OryzaLab", "selector", e);
            }
        });
    }

    @Override
    protected void onActivityResult(int uso, int res, Intent d) {
        super.onActivityResult(uso, res, d);
        if (res != RESULT_OK || d == null || d.getData() == null) return;
        Uri u = d.getData();
        String nombre = null;
        try (Cursor c = getContentResolver().query(u, new String[] {OpenableColumns.DISPLAY_NAME}, null, null, null)) {
            if (c != null && c.moveToFirst()) nombre = c.getString(0);
        } catch (Exception e) {
            android.util.Log.w("OryzaLab", "nombre", e);
        }
        nArchivo(uso, u.toString(), nombre == null ? "archivo" : nombre);
    }

    int descriptor(String uri, String modo) {
        try {
            ParcelFileDescriptor p = getContentResolver().openFileDescriptor(Uri.parse(uri), modo);
            return p == null ? -1 : p.detachFd();
        } catch (Exception e) {
            android.util.Log.e("OryzaLab", "descriptor", e);
            return -1;
        }
    }

    String carpeta() {
        return getFilesDir().getAbsolutePath();
    }

    // ----- Portapapeles, enlaces y descargas -----

    void copiar(String t) {
        runOnUiThread(() -> ((ClipboardManager) getSystemService(Context.CLIPBOARD_SERVICE)).setPrimaryClip(ClipData.newPlainText("OryzaLab", t)));
    }

    String pegar() throws Exception {
        FutureTask<String> f = new FutureTask<>(() -> {
            ClipData c = ((ClipboardManager) getSystemService(Context.CLIPBOARD_SERVICE)).getPrimaryClip();
            if (c == null || c.getItemCount() == 0) return null;
            CharSequence s = c.getItemAt(0).coerceToText(this);
            return s == null ? null : s.toString();
        });
        runOnUiThread(f);
        return f.get(3, TimeUnit.SECONDS);
    }

    void enlace(String u) {
        runOnUiThread(() -> {
            try {
                startActivity(new Intent(Intent.ACTION_VIEW, Uri.parse(u)));
            } catch (Exception e) {
                android.util.Log.e("OryzaLab", "enlace", e);
            }
        });
    }

    byte[] descargar(String u) {
        try {
            HttpURLConnection c = (HttpURLConnection) new URL(u).openConnection();
            c.setConnectTimeout(15000);
            c.setReadTimeout(15000);
            c.setRequestProperty("Accept", "application/vnd.github+json");
            c.setRequestProperty("User-Agent", "OryzaLab");
            try (InputStream e = c.getInputStream()) {
                ByteArrayOutputStream s = new ByteArrayOutputStream();
                byte[] b = new byte[16384];
                for (int n; (n = e.read(b)) > 0 && s.size() < 4 << 20; ) s.write(b, 0, n);
                return s.toByteArray();
            }
        } catch (Exception e) {
            android.util.Log.w("OryzaLab", "descargar", e);
            return null;
        }
    }

    // ----- Ventana -----

    void cerrar() {
        runOnUiThread(this::finish);
    }

    void tema(boolean claro) {
        runOnUiThread(() -> {
            if (Build.VERSION.SDK_INT >= 30) {
                int m = WindowInsetsController.APPEARANCE_LIGHT_STATUS_BARS | WindowInsetsController.APPEARANCE_LIGHT_NAVIGATION_BARS;
                WindowInsetsController c = getWindow().getInsetsController();
                if (c != null) c.setSystemBarsAppearance(claro ? m : 0, m);
            }
        });
    }

    void teclado(boolean ver) {
        runOnUiThread(() -> {
            InputMethodManager m = (InputMethodManager) getSystemService(Context.INPUT_METHOD_SERVICE);
            if (ver) {
                teclado.requestFocus();
                m.restartInput(teclado);
                m.showSoftInput(teclado, 0);
            } else {
                m.hideSoftInputFromWindow(teclado.getWindowToken(), 0);
            }
        });
    }

    /** Vista invisible que recibe lo que se escribe con el teclado en pantalla. */
    private static class Teclado extends View {
        Teclado(Context c) {
            super(c);
            setFocusable(true);
            setFocusableInTouchMode(true);
        }

        @Override
        public boolean onCheckIsTextEditor() {
            return true;
        }

        @Override
        public InputConnection onCreateInputConnection(EditorInfo o) {
            // Sin sugerencias: cada letra llega al momento
            o.inputType = InputType.TYPE_CLASS_TEXT | InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS | InputType.TYPE_TEXT_VARIATION_VISIBLE_PASSWORD;
            o.imeOptions = EditorInfo.IME_FLAG_NO_EXTRACT_UI | EditorInfo.IME_FLAG_NO_FULLSCREEN | EditorInfo.IME_ACTION_DONE;
            return new BaseInputConnection(this, false) {
                private String provisional = "";

                private void poner(String t) {
                    int igual = 0;
                    while (igual < t.length() && igual < provisional.length() && t.charAt(igual) == provisional.charAt(igual)) igual++;
                    if (provisional.length() > igual) nTecla(1, provisional.length() - igual);
                    if (t.length() > igual) nTexto(t.substring(igual));
                }

                @Override
                public boolean setComposingText(CharSequence t, int p) {
                    poner(t.toString());
                    provisional = t.toString();
                    return true;
                }

                @Override
                public boolean commitText(CharSequence t, int p) {
                    if (t.toString().equals("\n")) {
                        nTecla(2, 1);
                    } else {
                        poner(t.toString());
                    }
                    provisional = "";
                    return true;
                }

                @Override
                public boolean finishComposingText() {
                    provisional = "";
                    return true;
                }

                @Override
                public boolean deleteSurroundingText(int antes, int despues) {
                    nTecla(1, antes);
                    return true;
                }

                @Override
                public boolean performEditorAction(int a) {
                    nTecla(2, 1);
                    return true;
                }

                @Override
                public boolean sendKeyEvent(KeyEvent e) {
                    if (e.getAction() == KeyEvent.ACTION_DOWN) {
                        int c = e.getUnicodeChar();
                        if (e.getKeyCode() == KeyEvent.KEYCODE_DEL) nTecla(1, 1);
                        else if (e.getKeyCode() == KeyEvent.KEYCODE_ENTER) nTecla(2, 1);
                        else if (c >= 32) nTexto(new String(Character.toChars(c)));
                    }
                    return true;
                }
            };
        }
    }
}
