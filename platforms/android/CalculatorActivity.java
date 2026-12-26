package io.github.ann5t.pocketcw;

import android.app.Activity;
import android.content.Context;
import android.content.SharedPreferences;
import android.graphics.Bitmap;
import android.graphics.Canvas;
import android.graphics.Color;
import android.graphics.Insets;
import android.graphics.Paint;
import android.graphics.Rect;
import android.os.Build;
import android.os.Bundle;
import android.os.SystemClock;
import android.view.HapticFeedbackConstants;
import android.view.KeyEvent;
import android.view.MotionEvent;
import android.view.View;
import android.view.WindowInsets;
import android.view.accessibility.AccessibilityEvent;
import android.view.accessibility.AccessibilityManager;
import android.view.accessibility.AccessibilityNodeInfo;
import android.view.accessibility.AccessibilityNodeProvider;
import android.widget.FrameLayout;
import android.widget.TextView;
import java.nio.ByteBuffer;
import org.json.JSONArray;
import org.json.JSONException;
import org.json.JSONObject;

/** Native Android surface for Slint. Only system integration lives in Java. */
public final class CalculatorActivity extends Activity {
    static { System.loadLibrary("pocketcw"); }
    private static native boolean nativeInit(int width, int height, String data, long seed);
    private static native int nativeEvent(int kind, float x, float y, long millis);
    private static native int nativeKey(String key, long millis);
    private static native String nativeState(int kind);
    private static native boolean nativeDraw(ByteBuffer pixels);

    private final String stateKey = "calculator";
    private FrameLayout root;
    private Panel panel;
    private SharedPreferences prefs;
    private Boolean dark;

    @Override public void onCreate(Bundle saved) {
        super.onCreate(saved);
        prefs = getSharedPreferences("pocket", MODE_PRIVATE);
        if (Build.VERSION.SDK_INT >= 30) {
            getWindow().setDecorFitsSystemWindows(false);
            getWindow().setNavigationBarContrastEnforced(false);
        }
        root = new FrameLayout(this);
        int paper = Color.rgb(234,234,229);
        root.setBackgroundColor(paper);
        panel = new Panel(this);
        root.addView(panel, new FrameLayout.LayoutParams(-1, -1));
        if (Build.VERSION.SDK_INT >= 30) {
            root.setOnApplyWindowInsetsListener((view, windowInsets) -> {
                Insets edges = windowInsets.getInsets(WindowInsets.Type.systemBars() | WindowInsets.Type.displayCutout());
                view.setPadding(edges.left, edges.top, edges.right, edges.bottom);
                return WindowInsets.CONSUMED;
            });
        }
        setContentView(root);
        root.requestApplyInsets();
        panel.requestFocus();
    }

    private void bars(boolean night) {
        if (dark != null && dark == night) return;
        dark = night;
        int color = night ? Color.rgb(39,42,45) : Color.rgb(234,234,229);
        root.setBackgroundColor(color);
        if (Build.VERSION.SDK_INT >= 30 && getWindow().getInsetsController() != null) {
            int mask = android.view.WindowInsetsController.APPEARANCE_LIGHT_STATUS_BARS
                    | android.view.WindowInsetsController.APPEARANCE_LIGHT_NAVIGATION_BARS;
            getWindow().getInsetsController().setSystemBarsAppearance(night ? 0 : mask, mask);
        } else {
            // Android 10 can drop changes made during the first onSizeChanged
            // traversal. Apply the latest theme after the window is attached.
            View decor = getWindow().getDecorView();
            decor.post(() -> decor.setSystemUiVisibility(dark ? 0 :
                View.SYSTEM_UI_FLAG_LIGHT_STATUS_BAR | View.SYSTEM_UI_FLAG_LIGHT_NAVIGATION_BAR));
        }
        if (Build.VERSION.SDK_INT < 35) {
            getWindow().setStatusBarColor(color);
            getWindow().setNavigationBarColor(color);
        }
    }
    @Override protected void onPause() {
        if (panel != null) panel.pause();
        super.onPause();
    }
    @Override protected void onResume() {
        super.onResume();
        if (panel != null) panel.resume();
    }
    @Override public void onBackPressed() {
        if (panel != null && panel.ready && panel.info().optBoolean("back")) panel.key("↶");
        else super.onBackPressed();
    }
    @Override public boolean onKeyDown(int code, KeyEvent event) {
        if (panel != null && panel.ready) {
            String key = switch(code) {
                case KeyEvent.KEYCODE_ENTER, KeyEvent.KEYCODE_NUMPAD_ENTER, KeyEvent.KEYCODE_NUMPAD_EQUALS -> "EXE";
                case KeyEvent.KEYCODE_EQUALS -> event.getUnicodeChar() == '+' ? "+" : "EXE";
                case KeyEvent.KEYCODE_NUMPAD_ADD, KeyEvent.KEYCODE_PLUS -> "+";
                case KeyEvent.KEYCODE_NUMPAD_SUBTRACT -> "−";
                case KeyEvent.KEYCODE_NUMPAD_MULTIPLY -> "×";
                case KeyEvent.KEYCODE_NUMPAD_DIVIDE -> "÷";
                case KeyEvent.KEYCODE_NUMPAD_DOT -> ".";
                case KeyEvent.KEYCODE_DEL -> "⌫";
                case KeyEvent.KEYCODE_ESCAPE -> "AC";
                case KeyEvent.KEYCODE_DPAD_LEFT -> "◀";
                case KeyEvent.KEYCODE_DPAD_RIGHT -> "▶";
                case KeyEvent.KEYCODE_DPAD_UP -> "▲";
                case KeyEvent.KEYCODE_DPAD_DOWN -> "▼";
                case KeyEvent.KEYCODE_DPAD_CENTER -> "OK";
                case KeyEvent.KEYCODE_PAGE_UP -> "︽";
                case KeyEvent.KEYCODE_PAGE_DOWN -> "︾";
                default -> null;
            };
            if (key == null) {
                char ch = (char)event.getUnicodeChar();
                if ("0123456789.()+-*/^%".indexOf(ch) >= 0) key = String.valueOf(ch);
            }
            if (key != null) { panel.key(key); return true; }
        }
        return super.onKeyDown(code,event);
    }

    private final class Panel extends View {
        private ByteBuffer buffer;
        private Bitmap frame;
        private final Rect dst = new Rect();
        private final Paint paint = new Paint(Paint.FILTER_BITMAP_FLAG);
        private int pointerId = -1;
        private float sx = 1, sy = 1;
        private boolean ready, posted, paused;
        private JSONObject description;
        private final AccessibilityManager accessibility;
        private final Buttons buttons = new Buttons();
        private final Runnable save = () -> {
            if (ready) prefs.edit().putString(stateKey,nativeState(0)).apply();
        };
        private final Runnable poll = () -> {
            posted = false;
            if (ready && !paused) update(nativeEvent(4,0,0,SystemClock.uptimeMillis()));
        };
        Panel(Context context) {
            super(context);
            setFocusable(true);
            setFocusableInTouchMode(true);
            setImportantForAccessibility(IMPORTANT_FOR_ACCESSIBILITY_YES);
            accessibility = (AccessibilityManager)context.getSystemService(ACCESSIBILITY_SERVICE);
        }
        void pause() {
            paused = true;
            removeCallbacks(save);
            removeCallbacks(poll);
            posted = false;
            if (ready) {
                nativeEvent(3,0,0,SystemClock.uptimeMillis());
                pointerId = -1;
                save.run();
            }
        }
        void resume() {
            paused = false;
            if (ready) poll.run();
        }
        @Override protected void onSizeChanged(int w,int h,int oldW,int oldH) {
            if (w <= 0 || h <= 0) return;
            float factor = Math.min(1f,(float)Math.sqrt(2800000.0 / ((double)w*h)));
            int pw = Math.max(1,Math.round(w*factor)), ph = Math.max(1,Math.round(h*factor));
            sx = (float)pw/w; sy = (float)ph/h;
            dst.set(0,0,w,h);
            buffer = ByteBuffer.allocateDirect(pw*ph*4);
            frame = Bitmap.createBitmap(pw, ph, Bitmap.Config.ARGB_8888);
            if (!ready) {
                ready = nativeInit(pw,ph,prefs.getString(stateKey,""),System.nanoTime());
                if (!ready) {
                    TextView error = new TextView(getContext());
                    error.setText("显示初始化失败，请重新打开计算器");
                    post(() -> setContentView(error));
                    return;
                }
            }
            description = null;
            pointerId = -1;
            update(nativeEvent(5,pw,ph,SystemClock.uptimeMillis()));
        }
        @Override protected void onDraw(Canvas canvas) {
            if (!ready || frame == null) return;
            buffer.clear();
            if (nativeDraw(buffer)) {
                frame.copyPixelsFromBuffer(buffer);
                canvas.drawBitmap(frame, null, dst, paint);
            }
        }
        private void update(int flags) {
            bars((flags & 8) != 0);
            if ((flags & 1) != 0) {
                description = null;
                removeCallbacks(save);
                postDelayed(save,350);
                if (accessibility.isEnabled()) sendAccessibilityEvent(AccessibilityEvent.TYPE_WINDOW_CONTENT_CHANGED);
            }
            if ((flags & 4) != 0) performHapticFeedback(HapticFeedbackConstants.KEYBOARD_TAP);
            if ((flags & 2) != 0 && !posted && !paused) {
                posted = true;
                postOnAnimation(poll);
            }
            invalidate();
        }
        void key(String k) { if(ready) update(nativeKey(k,SystemClock.uptimeMillis())); }
        @Override public boolean onTouchEvent(MotionEvent e) {
            if (!ready) return false;
            int a=e.getActionMasked(), i=e.getActionIndex(), kind;
            switch (a) {
                case MotionEvent.ACTION_DOWN:
                    pointerId=e.getPointerId(i);kind=0;break;
                case MotionEvent.ACTION_MOVE:
                    i=e.findPointerIndex(pointerId);
                    if (i<0) return true;
                    kind=2;break;
                case MotionEvent.ACTION_UP:
                case MotionEvent.ACTION_POINTER_UP:
                    if (e.getPointerId(i)!=pointerId) return true;
                    pointerId=-1;kind=1;break;
                case MotionEvent.ACTION_CANCEL:
                    pointerId=-1;kind=3;break;
                default:return true;
            }
            update(nativeEvent(kind,e.getX(i)*sx,e.getY(i)*sy,e.getEventTime()));
            return true;
        }
        JSONObject info() {
            if (description != null) return description;
            try { description = new JSONObject(nativeState(1)); }
            catch (JSONException error) { description = new JSONObject(); }
            return description;
        }
        @Override public AccessibilityNodeProvider getAccessibilityNodeProvider() { return ready ? buttons : null; }
        @Override public boolean dispatchHoverEvent(MotionEvent e) {
            if (ready && accessibility.isTouchExplorationEnabled()) {
                buttons.hover(e);return true;
            }
            return super.dispatchHoverEvent(e);
        }
        private final class Buttons extends AccessibilityNodeProvider {
            private int focus=-1, hoverId=-1;
            private Rect bounds(JSONArray row) {
                return new Rect((int)(row.optDouble(2)/sx),(int)(row.optDouble(3)/sy),
                    (int)((row.optDouble(2)+row.optDouble(4))/sx),(int)((row.optDouble(3)+row.optDouble(5))/sy));
            }
            @Override public AccessibilityNodeInfo createAccessibilityNodeInfo(int id) {
                JSONArray rows=info().optJSONArray("keys");
                if (rows==null) return null;
                if (id==HOST_VIEW_ID) {
                    AccessibilityNodeInfo node=AccessibilityNodeInfo.obtain(Panel.this);
                    Panel.this.onInitializeAccessibilityNodeInfo(node);
                    for(int i=0;i<rows.length();i++) node.addChild(Panel.this,i);
                    return node;
                }
                JSONArray row=rows.optJSONArray(id);
                if (row==null) return null;
                boolean button=!row.optString(0).isEmpty();
                AccessibilityNodeInfo n=AccessibilityNodeInfo.obtain();
                n.setParent(Panel.this);
                n.setSource(Panel.this,id);
                n.setPackageName(getPackageName());
                n.setClassName(button ? "android.widget.Button" : "android.widget.TextView");
                n.setContentDescription(row.optString(1));
                n.setEnabled(true);n.setVisibleToUser(isShown());n.setFocusable(true);
                n.setClickable(button);n.setAccessibilityFocused(id==focus);
                if (button) n.addAction(AccessibilityNodeInfo.ACTION_CLICK);
                n.addAction(id==focus ? AccessibilityNodeInfo.ACTION_CLEAR_ACCESSIBILITY_FOCUS : AccessibilityNodeInfo.ACTION_ACCESSIBILITY_FOCUS);
                Rect rect=bounds(row);n.setBoundsInParent(rect);
                int[] xy=new int[2];getLocationOnScreen(xy);rect.offset(xy[0],xy[1]);n.setBoundsInScreen(rect);
                return n;
            }
            private void send(int id,int type){
                if(id<0||!accessibility.isEnabled()) return;
                AccessibilityEvent e=AccessibilityEvent.obtain(type);
                e.setSource(Panel.this,id);e.setPackageName(getPackageName());
                e.setClassName("android.widget.Button");getParent().requestSendAccessibilityEvent(Panel.this,e);
            }
            void hover(MotionEvent e) {
                JSONArray rows=info().optJSONArray("keys");
                int id=-1;
                if(e.getActionMasked()!=MotionEvent.ACTION_HOVER_EXIT && rows!=null)
                    for (int i=0;i<rows.length();i++)
                        if(bounds(rows.optJSONArray(i)).contains((int)e.getX(),(int)e.getY())) { id=i;break; }
                if (id!=hoverId){
                    send(hoverId,AccessibilityEvent.TYPE_VIEW_HOVER_EXIT);
                    send(id,AccessibilityEvent.TYPE_VIEW_HOVER_ENTER);hoverId=id;
                }
            }
            @Override public boolean performAction(int id,int action,Bundle args) {
                JSONArray rows=info().optJSONArray("keys");
                if(rows==null||id<0||id>=rows.length())return false;
                if(action==AccessibilityNodeInfo.ACTION_CLICK){
                    String command=rows.optJSONArray(id).optString(0);
                    if(command.isEmpty())return false;
                    key(command);send(id,AccessibilityEvent.TYPE_VIEW_CLICKED);announceForAccessibility(info().optString("text"));return true;
                }
                if(action==AccessibilityNodeInfo.ACTION_ACCESSIBILITY_FOCUS){
                    if (focus!=id)send(focus,AccessibilityEvent.TYPE_VIEW_ACCESSIBILITY_FOCUS_CLEARED);
                    focus=id;send(focus,AccessibilityEvent.TYPE_VIEW_ACCESSIBILITY_FOCUSED);return true;
                }
                if(action==AccessibilityNodeInfo.ACTION_CLEAR_ACCESSIBILITY_FOCUS&&focus==id){
                    send(focus,AccessibilityEvent.TYPE_VIEW_ACCESSIBILITY_FOCUS_CLEARED);focus=-1;return true;
                }
                return false;
            }
        }
    }
}
