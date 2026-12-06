// SPDX-License-Identifier: Apache-2.0
package tf.trom.parsimonia;

import android.app.Activity;
import android.app.AlertDialog;
import android.content.Intent;
import android.graphics.Typeface;
import android.net.Uri;
import android.os.Bundle;
import android.text.InputType;
import android.util.TypedValue;
import android.view.Gravity;
import android.view.View;
import android.view.ViewGroup;
import android.webkit.WebResourceError;
import android.webkit.WebResourceRequest;
import android.webkit.WebResourceResponse;
import android.webkit.WebSettings;
import android.webkit.WebView;
import android.webkit.WebViewClient;
import android.widget.Button;
import android.widget.EditText;
import android.widget.FrameLayout;
import android.widget.LinearLayout;
import android.widget.TextView;

import java.util.regex.Pattern;

/**
 * Companion to the PARSIMONIA desktop program: shows, read-only, the status and usage page
 * that the computer serves on the local network. The address arrives through a
 * parsimonia://open?u=... link (button on the page opened by scanning the QR code) or is typed in.
 */
public class MainActivity extends Activity {
    private static final String PREFS = "parsimonia";
    private static final String KEY_URL = "url";
    private static final Pattern PRIVATE_HOST = Pattern.compile(
            "^(10\\.\\d{1,3}\\.\\d{1,3}\\.\\d{1,3}"
            + "|192\\.168\\.\\d{1,3}\\.\\d{1,3}"
            + "|172\\.(1[6-9]|2\\d|3[01])\\.\\d{1,3}\\.\\d{1,3}"
            + "|169\\.254\\.\\d{1,3}\\.\\d{1,3}"
            + "|100\\.(6[4-9]|[7-9]\\d|1[01]\\d|12[0-7])\\.\\d{1,3}\\.\\d{1,3})$");
    private static final Pattern TOKEN = Pattern.compile("^[0-9a-f]{32}$");

    private FrameLayout root;
    private LinearLayout setup;
    private LinearLayout connected;
    private WebView web;
    private TextView problem;
    private TextView setupError;
    private EditText input;
    private boolean failed;

    @Override
    protected void onCreate(Bundle state) {
        super.onCreate(state);
        root = new FrameLayout(this);
        buildSetup();
        buildConnected();
        setContentView(root);
        show();
        offer(addressFrom(getIntent()));
    }

    @Override
    protected void onNewIntent(Intent intent) {
        super.onNewIntent(intent);
        setIntent(intent);
        offer(addressFrom(intent));
    }

    /** A link may set the first address silently, but replacing a saved one needs the user's consent. */
    private void offer(String linked) {
        if (linked == null || linked.equals(saved())) {
            return;
        }
        if (!isValid(saved())) {
            save(linked);
            show();
            return;
        }
        new AlertDialog.Builder(this)
                .setTitle("Înlocuiești calculatorul asociat?")
                .setMessage("Un link cere conectarea aplicației la alt calculator: " + Uri.parse(linked).getHost()
                        + ". Acceptă doar dacă tocmai ai scanat codul de pe calculatorul tău.")
                .setPositiveButton("Înlocuiește", (dialog, which) -> {
                    save(linked);
                    show();
                })
                .setNegativeButton("Păstrează", null)
                .show();
    }

    @Override
    protected void onDestroy() {
        if (web != null) {
            web.destroy();
        }
        super.onDestroy();
    }

    /** Only plain-HTTP addresses of a private network, carrying a pairing code, are accepted. */
    static boolean isValid(String address) {
        if (address == null) {
            return false;
        }
        Uri u = Uri.parse(address.trim());
        String host = u.getHost();
        String token = u.isHierarchical() ? u.getQueryParameter("t") : null;
        return "http".equals(u.getScheme()) && host != null && PRIVATE_HOST.matcher(host).matches()
                && token != null && TOKEN.matcher(token).matches();
    }

    private static String addressFrom(Intent intent) {
        Uri data = intent == null ? null : intent.getData();
        if (data == null || !"parsimonia".equals(data.getScheme()) || !data.isHierarchical()) {
            return null;
        }
        String address = data.getQueryParameter("u");
        return isValid(address) ? address.trim() : null;
    }

    private String saved() {
        return getSharedPreferences(PREFS, MODE_PRIVATE).getString(KEY_URL, "");
    }

    private void save(String address) {
        getSharedPreferences(PREFS, MODE_PRIVATE).edit().putString(KEY_URL, address).apply();
    }

    private void show() {
        String address = saved();
        boolean has = isValid(address);
        setup.setVisibility(has ? View.GONE : View.VISIBLE);
        connected.setVisibility(has ? View.VISIBLE : View.GONE);
        if (has) {
            load(address);
        }
    }

    private void load(String address) {
        failed = false;
        problem.setVisibility(View.GONE);
        web.setVisibility(View.VISIBLE);
        web.loadUrl(address);
    }

    private void fail(String message) {
        failed = true;
        problem.setText(message);
        problem.setVisibility(View.VISIBLE);
        web.setVisibility(View.GONE);
    }

    private int dp(int value) {
        return Math.round(TypedValue.applyDimension(TypedValue.COMPLEX_UNIT_DIP, value, getResources().getDisplayMetrics()));
    }

    private TextView text(String content, int sizeSp, boolean bold) {
        TextView t = new TextView(this);
        t.setText(content);
        t.setTextSize(TypedValue.COMPLEX_UNIT_SP, sizeSp);
        if (bold) {
            t.setTypeface(Typeface.DEFAULT_BOLD);
        }
        t.setPadding(0, 0, 0, dp(14));
        return t;
    }

    private void buildSetup() {
        setup = new LinearLayout(this);
        setup.setOrientation(LinearLayout.VERTICAL);
        setup.setPadding(dp(24), dp(40), dp(24), dp(24));
        setup.addView(text("PARSIMONIA", 28, true));
        setup.addView(text("Vezi pe telefon starea și consumul Claude Code de pe calculatorul tău.", 17, false));
        setup.addView(text("1. Pornește PARSIMONIA pe calculator.\n"
                + "2. Apasă „Arată codul pentru telefon”.\n"
                + "3. Scanează codul cu camera telefonului.\n"
                + "4. În pagina deschisă, apasă „Deschide în aplicație”.", 16, false));
        setup.addView(text("Sau scrie aici adresa afișată sub cod:", 16, false));

        input = new EditText(this);
        input.setHint("http://192.168…");
        input.setSingleLine(true);
        input.setInputType(InputType.TYPE_CLASS_TEXT | InputType.TYPE_TEXT_VARIATION_URI);
        setup.addView(input);

        Button connect = new Button(this);
        connect.setText("Conectează");
        connect.setOnClickListener(v -> {
            String address = input.getText().toString().trim();
            if (isValid(address)) {
                setupError.setVisibility(View.GONE);
                save(address);
                show();
            } else {
                setupError.setVisibility(View.VISIBLE);
            }
        });
        setup.addView(connect);

        setupError = text("Adresa nu este cea afișată de PARSIMONIA pe calculator. Copiaz-o întocmai, cu tot cu partea de după „?t=”.", 15, false);
        setupError.setTextColor(0xFFA4332B);
        setupError.setPadding(0, dp(14), 0, 0);
        setupError.setVisibility(View.GONE);
        setup.addView(setupError);

        root.addView(setup, new FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT));
    }

    private void buildConnected() {
        connected = new LinearLayout(this);
        connected.setOrientation(LinearLayout.VERTICAL);

        FrameLayout content = new FrameLayout(this);
        web = new WebView(this);
        WebSettings settings = web.getSettings();
        settings.setJavaScriptEnabled(true); // the page is the program's own, served by the user's computer
        settings.setAllowFileAccess(false);
        settings.setAllowContentAccess(false);
        settings.setUserAgentString(settings.getUserAgentString() + " PARSIMONIA-App");
        web.setWebViewClient(new WebViewClient() {
            @Override
            public boolean shouldOverrideUrlLoading(WebView view, WebResourceRequest request) {
                // Never leave the paired computer's page.
                Uri base = Uri.parse(saved());
                Uri next = request.getUrl();
                boolean same = "http".equals(next.getScheme()) && base.getHost() != null
                        && base.getHost().equals(next.getHost()) && base.getPort() == next.getPort();
                return !same;
            }

            @Override
            public void onReceivedError(WebView view, WebResourceRequest request, WebResourceError error) {
                if (request.isForMainFrame()) {
                    fail("Calculatorul nu răspunde.\n\nPornește PARSIMONIA pe calculator, apasă „Arată codul pentru telefon” "
                            + "și verifică dacă telefonul este în aceeași rețea Wi-Fi. Apoi apasă „Reîncarcă”.");
                }
            }

            @Override
            public void onReceivedHttpError(WebView view, WebResourceRequest request, WebResourceResponse response) {
                if (request.isForMainFrame()) {
                    fail("Codul de asociere nu mai este valabil.\n\nApasă „Deconectează” și scanează din nou codul afișat pe calculator.");
                }
            }

            @Override
            public void onPageFinished(WebView view, String url) {
                if (!failed) {
                    problem.setVisibility(View.GONE);
                    web.setVisibility(View.VISIBLE);
                }
            }
        });
        content.addView(web, new FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT));

        problem = text("", 17, false);
        problem.setPadding(dp(24), dp(40), dp(24), dp(24));
        problem.setVisibility(View.GONE);
        content.addView(problem, new FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT));

        connected.addView(content, new LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f));

        LinearLayout bar = new LinearLayout(this);
        bar.setOrientation(LinearLayout.HORIZONTAL);
        bar.setGravity(Gravity.CENTER);
        bar.setPadding(dp(12), dp(6), dp(12), dp(6));
        Button reload = new Button(this);
        reload.setText("Reîncarcă");
        reload.setOnClickListener(v -> load(saved()));
        Button disconnect = new Button(this);
        disconnect.setText("Deconectează");
        disconnect.setOnClickListener(v -> {
            save("");
            web.loadUrl("about:blank");
            show();
        });
        LinearLayout.LayoutParams half = new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f);
        bar.addView(reload, half);
        bar.addView(disconnect, half);
        connected.addView(bar, new LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT));

        root.addView(connected, new FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT));
    }
}
