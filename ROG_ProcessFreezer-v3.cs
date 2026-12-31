using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Drawing.Text;
using System.IO;
using System.Linq;
using System.Runtime.InteropServices;
using System.Security.Principal;
using System.Text;
using System.Threading;
using System.Threading.Tasks;
using System.Windows.Forms;

namespace ROGProcessFreezer
{
    public enum SortColumn { Name, Gpu, Cpu }

    // 青春毛玻璃胶囊色板：深空蓝紫底 + 鲜活功能色，语义统一
    internal static class UiTheme
    {
        // 背景（拒绝死黑）
        public static readonly Color BackdropTop = Color.FromArgb(13, 18, 32);      // #0D1220
        public static readonly Color BackdropBottom = Color.FromArgb(17, 24, 39);   // #111827
        public static readonly Color GlowBlue = Color.FromArgb(59, 155, 255);
        public static readonly Color GlowPurple = Color.FromArgb(155, 123, 255);
        public static readonly Color GlowMint = Color.FromArgb(34, 211, 166);

        // 鲜活功能色（双色渐变）
        public static readonly Color PrimaryTop = Color.FromArgb(59, 155, 255);     // #3B9BFF
        public static readonly Color PrimaryBottom = Color.FromArgb(34, 114, 255);  // #2272FF
        public static readonly Color PrimaryTopHover = Color.FromArgb(84, 172, 255);
        public static readonly Color PrimaryBottomHover = Color.FromArgb(52, 132, 255);
        public static readonly Color PrimaryTopPressed = Color.FromArgb(46, 132, 230);
        public static readonly Color PrimaryBottomPressed = Color.FromArgb(26, 98, 224);
        public static readonly Color FreshTop = Color.FromArgb(34, 211, 166);       // #22D3A6
        public static readonly Color FreshBottom = Color.FromArgb(14, 165, 233);    // #0EA5E9
        public static readonly Color WarmTop = Color.FromArgb(255, 159, 67);        // #FF9F43
        public static readonly Color WarmBottom = Color.FromArgb(255, 107, 107);    // #FF6B6B
        public static readonly Color WarmTopPressed = Color.FromArgb(238, 143, 52);
        public static readonly Color WarmBottomPressed = Color.FromArgb(236, 92, 92);

        // 文本
        public static readonly Color TextPrimary = Color.FromArgb(248, 250, 255);
        public static readonly Color TextSecondary = Color.FromArgb(169, 183, 208);
        public static readonly Color TextTertiary = Color.FromArgb(107, 122, 150);

        // 深色玻璃胶囊：烟熏通透底（#243044 72% -> #141B29 62%）
        public static readonly Color GlassTop = Color.FromArgb(184, 36, 48, 68);
        public static readonly Color GlassBottom = Color.FromArgb(158, 20, 27, 41);
        public static readonly Color GlassTopHover = Color.FromArgb(204, 52, 68, 96);
        public static readonly Color GlassBottomHover = Color.FromArgb(182, 32, 42, 62);
        public static readonly Color GlassTopPressed = Color.FromArgb(176, 28, 38, 54);
        public static readonly Color GlassBottomPressed = Color.FromArgb(160, 15, 21, 33);

        // 1px 渐变高光边（White 32% -> White 8%）
        public static readonly Color EdgeTop = Color.FromArgb(82, 255, 255, 255);
        public static readonly Color EdgeBottom = Color.FromArgb(20, 255, 255, 255);
        public static readonly Color EdgeTopHover = Color.FromArgb(128, 255, 255, 255);
        public static readonly Color EdgeBottomHover = Color.FromArgb(36, 255, 255, 255);

        // 选中排序胶囊：蓝紫渐变描边 + 半透明彩底
        public static readonly Color ActiveEdgeTop = Color.FromArgb(235, 92, 180, 255);
        public static readonly Color ActiveEdgeBottom = Color.FromArgb(210, 155, 123, 255);
        public static readonly Color ActiveFillTop = Color.FromArgb(124, 59, 155, 255);
        public static readonly Color ActiveFillBottom = Color.FromArgb(112, 108, 99, 255);
        public static readonly Color ActiveFillTopHover = Color.FromArgb(144, 78, 170, 255);
        public static readonly Color ActiveFillBottomHover = Color.FromArgb(130, 122, 112, 255);
        public static readonly Color ActiveFillTopPressed = Color.FromArgb(112, 48, 140, 242);
        public static readonly Color ActiveFillBottomPressed = Color.FromArgb(104, 94, 86, 244);

        // 内容卡片（烟熏玻璃，大圆角）
        public static readonly Color CardTop = Color.FromArgb(198, 38, 52, 76);
        public static readonly Color CardBottom = Color.FromArgb(172, 20, 28, 44);
        public static readonly Color CardTopHover = Color.FromArgb(218, 52, 70, 100);
        public static readonly Color CardBottomHover = Color.FromArgb(194, 28, 38, 58);
        public static readonly Color CardTopPressed = Color.FromArgb(212, 32, 44, 64);
        public static readonly Color CardBottomPressed = Color.FromArgb(194, 16, 22, 36);
        public static readonly Color CardEdgeTop = Color.FromArgb(72, 255, 255, 255);
        public static readonly Color CardEdgeBottom = Color.FromArgb(18, 255, 255, 255);
        public static readonly Color CardEdgeTopHover = Color.FromArgb(128, 150, 210, 255);
        public static readonly Color CardEdgeBottomHover = Color.FromArgb(42, 255, 255, 255);

        // 冻结状态卡片（暖阳橙 -> 蜜桃红）
        public static readonly Color FrozenTop = Color.FromArgb(212, 90, 52, 32);
        public static readonly Color FrozenBottom = Color.FromArgb(184, 44, 28, 38);
        public static readonly Color FrozenTopHover = Color.FromArgb(226, 106, 60, 36);
        public static readonly Color FrozenBottomHover = Color.FromArgb(200, 54, 34, 44);
        public static readonly Color FrozenTopPressed = Color.FromArgb(204, 80, 46, 30);
        public static readonly Color FrozenBottomPressed = Color.FromArgb(190, 38, 25, 34);
        public static readonly Color FrozenEdgeTop = Color.FromArgb(232, 255, 159, 67);
        public static readonly Color FrozenEdgeBottom = Color.FromArgb(175, 255, 107, 107);
        public static readonly Color FrozenSubText = Color.FromArgb(255, 211, 166);
        public static readonly Color FrozenGpuText = Color.FromArgb(255, 180, 94);
        public static readonly Color FrozenCpuText = Color.FromArgb(255, 142, 122);

        // 指标与空槽位
        public static readonly Color GpuText = Color.FromArgb(46, 230, 184);
        public static readonly Color CpuText = Color.FromArgb(56, 189, 248);
        public static readonly Color EmptyText = Color.FromArgb(85, 98, 122);
        public static readonly Color EmptyCardTop = Color.FromArgb(16, 255, 255, 255);
        public static readonly Color EmptyCardBottom = Color.FromArgb(8, 255, 255, 255);
        public static readonly Color EmptyEdge = Color.FromArgb(16, 255, 255, 255);
        public static readonly Color Separator = Color.FromArgb(28, 255, 255, 255);
        public static readonly Color ToggleTrackOff = Color.FromArgb(46, 255, 255, 255);

        public static GraphicsPath CreateRoundedPath(Rectangle bounds, int radius)
        {
            GraphicsPath path = new GraphicsPath();
            if (radius <= 0 || bounds.Width <= 0 || bounds.Height <= 0) { path.AddRectangle(bounds); return path; }
            int d = Math.Min(radius * 2, Math.Min(bounds.Width, bounds.Height));
            path.AddArc(bounds.X, bounds.Y, d, d, 180, 90);
            path.AddArc(bounds.Right - d, bounds.Y, d, d, 270, 90);
            path.AddArc(bounds.Right - d, bounds.Bottom - d, d, d, 0, 90);
            path.AddArc(bounds.X, bounds.Bottom - d, d, d, 90, 90);
            path.CloseFigure();
            return path;
        }

        public static LinearGradientBrush CreateVerticalBrush(Rectangle bounds, Color top, Color bottom)
        {
            int h = Math.Max(1, bounds.Height);
            return new LinearGradientBrush(new Rectangle(bounds.X, bounds.Y, Math.Max(1, bounds.Width), h + 1), top, bottom, LinearGradientMode.Vertical);
        }

        // 胶囊/圆角矩形顶部的 1px 玻璃高光
        public static void DrawTopHighlight(Graphics g, Rectangle rect, int cornerRadius, Color edgeTop)
        {
            int inset = cornerRadius > 100 ? rect.Height / 2 : cornerRadius;
            int x1 = rect.X + inset + 2;
            int x2 = rect.Right - inset - 2;
            if (x2 - x1 < 4) return;
            int alpha = Math.Min(255, edgeTop.A + 20);
            using (Pen highlight = new Pen(Color.FromArgb(alpha, 255, 255, 255), 1f))
                g.DrawLine(highlight, x1, 1, x2, 1);
        }
    }

    // 按压缩放回弹（0.95 倍）；系统关闭动画时直接切换，不做补间
    public class PressAnimator : IDisposable
    {
        [DllImport("user32.dll")] private static extern bool SystemParametersInfo(uint uiAction, uint uiParam, ref bool pvParam, uint fWinIni);
        private const uint SPI_GETCLIENTAREAANIMATION = 0x1042;

        private readonly System.Windows.Forms.Timer timer;
        private readonly Action invalidate;
        private float current = 1f, target = 1f;

        public float PressedScale { get; set; }
        public float Scale { get { return current; } }

        public PressAnimator(Action invalidate)
        {
            PressedScale = 0.95f;
            this.invalidate = invalidate;
            timer = new System.Windows.Forms.Timer();
            timer.Interval = 15;
            timer.Tick += delegate { Step(); };
        }

        private static bool AnimationsEnabled()
        {
            try
            {
                bool enabled = true;
                if (SystemParametersInfo(SPI_GETCLIENTAREAANIMATION, 0, ref enabled, 0)) return enabled;
            }
            catch { }
            return true;
        }

        public void Press()
        {
            if (!AnimationsEnabled()) { current = PressedScale; target = PressedScale; timer.Stop(); invalidate(); return; }
            target = PressedScale;
            if (!timer.Enabled) timer.Start();
        }

        public void Release()
        {
            if (!AnimationsEnabled()) { current = 1f; target = 1f; timer.Stop(); invalidate(); return; }
            if (current > 0.995f) { current = 1f; target = 1f; return; }
            target = 1.03f;
            if (!timer.Enabled) timer.Start();
        }

        private void Step()
        {
            float next = current + (target - current) * 0.4f;
            if (Math.Abs(target - next) < 0.004f)
            {
                next = target;
                if (target > 1f) target = 1f;
                else timer.Stop();
            }
            current = next;
            invalidate();
        }

        public void Dispose() { timer.Dispose(); }
    }

    // 毛玻璃胶囊按钮：双色渐变填充 + 1px 渐变高光边 + 悬停提亮 + 按压缩放回弹
    public class RoundedButton : Button
    {
        private bool isHovered, isPressed;
        private readonly PressAnimator animator;

        public RoundedButton()
        {
            SetStyle(ControlStyles.UserPaint | ControlStyles.AllPaintingInWmPaint | ControlStyles.OptimizedDoubleBuffer | ControlStyles.ResizeRedraw | ControlStyles.SupportsTransparentBackColor, true);
            BackColor = Color.Transparent;
            FlatStyle = FlatStyle.Flat;
            FlatAppearance.BorderSize = 0;
            Cursor = Cursors.Hand;
            CornerRadius = 999;
            animator = new PressAnimator(new Action(delegate { Invalidate(); }));
            FillTop = UiTheme.GlassTop; FillBottom = UiTheme.GlassBottom;
            HoverFillTop = UiTheme.GlassTopHover; HoverFillBottom = UiTheme.GlassBottomHover;
            PressedFillTop = UiTheme.GlassTopPressed; PressedFillBottom = UiTheme.GlassBottomPressed;
            EdgeTop = UiTheme.EdgeTop; EdgeBottom = UiTheme.EdgeBottom;
            HoverEdgeTop = UiTheme.EdgeTopHover; HoverEdgeBottom = UiTheme.EdgeBottomHover;
            PressedEdgeTop = UiTheme.EdgeTopHover; PressedEdgeBottom = UiTheme.EdgeBottomHover;
        }

        public int CornerRadius { get; set; }
        public bool TextShadow { get; set; }
        public Color FillTop { get; set; }
        public Color FillBottom { get; set; }
        public Color HoverFillTop { get; set; }
        public Color HoverFillBottom { get; set; }
        public Color PressedFillTop { get; set; }
        public Color PressedFillBottom { get; set; }
        public Color EdgeTop { get; set; }
        public Color EdgeBottom { get; set; }
        public Color HoverEdgeTop { get; set; }
        public Color HoverEdgeBottom { get; set; }
        public Color PressedEdgeTop { get; set; }
        public Color PressedEdgeBottom { get; set; }

        protected override void OnMouseEnter(EventArgs e) { isHovered = true; Invalidate(); base.OnMouseEnter(e); }
        protected override void OnMouseLeave(EventArgs e) { isHovered = false; isPressed = false; animator.Release(); Invalidate(); base.OnMouseLeave(e); }
        protected override void OnMouseDown(MouseEventArgs e) { if (e.Button == MouseButtons.Left) { isPressed = true; animator.Press(); Invalidate(); } base.OnMouseDown(e); }
        protected override void OnMouseUp(MouseEventArgs e) { isPressed = false; animator.Release(); Invalidate(); base.OnMouseUp(e); }
        protected override void OnEnabledChanged(EventArgs e) { Invalidate(); base.OnEnabledChanged(e); }
        protected override void OnGotFocus(EventArgs e) { Invalidate(); base.OnGotFocus(e); }
        protected override void OnLostFocus(EventArgs e) { Invalidate(); base.OnLostFocus(e); }
        protected override void OnTextChanged(EventArgs e) { Invalidate(); base.OnTextChanged(e); }

        protected override void Dispose(bool disposing)
        {
            if (disposing) animator.Dispose();
            base.Dispose(disposing);
        }

        protected override void OnPaint(PaintEventArgs e)
        {
            OnPaintBackground(e);
            Graphics g = e.Graphics;
            g.SmoothingMode = SmoothingMode.AntiAlias;
            g.PixelOffsetMode = PixelOffsetMode.HighQuality;
            g.TextRenderingHint = TextRenderingHint.ClearTypeGridFit;

            float s = animator.Scale;
            if (s != 1f)
            {
                g.TranslateTransform(Width / 2f, Height / 2f);
                g.ScaleTransform(s, s);
                g.TranslateTransform(-Width / 2f, -Height / 2f);
            }

            Color top = isPressed ? PressedFillTop : (isHovered ? HoverFillTop : FillTop);
            Color bottom = isPressed ? PressedFillBottom : (isHovered ? HoverFillBottom : FillBottom);
            Color et = isPressed ? PressedEdgeTop : (isHovered ? HoverEdgeTop : EdgeTop);
            Color eb = isPressed ? PressedEdgeBottom : (isHovered ? HoverEdgeBottom : EdgeBottom);
            if (!Enabled)
            {
                top = Color.FromArgb(110, FillTop); bottom = Color.FromArgb(96, FillBottom);
                et = Color.FromArgb(22, 255, 255, 255); eb = Color.FromArgb(10, 255, 255, 255);
            }

            Rectangle rect = new Rectangle(0, 0, Width - 1, Height - 1);
            using (GraphicsPath path = UiTheme.CreateRoundedPath(rect, CornerRadius))
            {
                using (LinearGradientBrush brush = UiTheme.CreateVerticalBrush(rect, top, bottom)) g.FillPath(brush, path);
                using (LinearGradientBrush edge = UiTheme.CreateVerticalBrush(rect, et, eb))
                using (Pen pen = new Pen(edge, 1.25f)) { pen.Alignment = PenAlignment.Center; g.DrawPath(pen, path); }
                if (et.A > 30) UiTheme.DrawTopHighlight(g, rect, CornerRadius, et);
            }

            Color textColor = Enabled ? ForeColor : UiTheme.TextTertiary;
            TextFormatFlags flags = TextFormatFlags.EndEllipsis | TextFormatFlags.NoPrefix | TextFormatFlags.VerticalCenter | TextFormatFlags.SingleLine;
            if (TextAlign == ContentAlignment.MiddleLeft) flags |= TextFormatFlags.Left;
            else if (TextAlign == ContentAlignment.MiddleRight) flags |= TextFormatFlags.Right;
            else flags |= TextFormatFlags.HorizontalCenter;

            Rectangle textRect = new Rectangle(Padding.Left + 3, 0, Math.Max(8, Width - Padding.Left - Padding.Right - 6), Height - 1);
            if (TextShadow && Enabled)
            {
                Rectangle shadowRect = new Rectangle(textRect.X, textRect.Y + 1, textRect.Width, textRect.Height);
                TextRenderer.DrawText(g, Text, Font, shadowRect, Color.FromArgb(85, 0, 0, 0), flags);
            }
            TextRenderer.DrawText(g, Text, Font, textRect, textColor, flags);

            if (Focused && ShowFocusCues && Enabled)
            {
                Rectangle focusRect = Rectangle.Inflate(rect, -4, -4);
                ControlPaint.DrawFocusRectangle(g, focusRect, Color.White, Color.FromArgb(0, 0, 0));
            }
        }
    }

    // 置顶开关：玻璃胶囊 + 右侧小拨轨（选中为薄荷->湖蓝渐变），保持与胶囊按钮一致的可点性
    public class CapsuleToggle : Control
    {
        private bool isChecked, isHovered;
        private readonly PressAnimator animator;
        private readonly Font textFont;

        public event EventHandler CheckedChanged;

        public CapsuleToggle()
        {
            SetStyle(ControlStyles.UserPaint | ControlStyles.AllPaintingInWmPaint | ControlStyles.OptimizedDoubleBuffer | ControlStyles.ResizeRedraw | ControlStyles.Selectable | ControlStyles.SupportsTransparentBackColor, true);
            BackColor = Color.Transparent;
            Cursor = Cursors.Hand;
            TabStop = true;
            textFont = new Font("Microsoft YaHei UI", 9.5f, FontStyle.Bold);
            animator = new PressAnimator(new Action(delegate { Invalidate(); }));
            animator.PressedScale = 0.95f;
        }

        public bool Checked
        {
            get { return isChecked; }
            set
            {
                if (isChecked == value) return;
                isChecked = value;
                Invalidate();
                EventHandler handler = CheckedChanged;
                if (handler != null) handler(this, EventArgs.Empty);
            }
        }

        protected override void OnClick(EventArgs e) { Checked = !Checked; base.OnClick(e); }
        protected override void OnMouseEnter(EventArgs e) { isHovered = true; Invalidate(); base.OnMouseEnter(e); }
        protected override void OnMouseLeave(EventArgs e) { isHovered = false; animator.Release(); Invalidate(); base.OnMouseLeave(e); }
        protected override void OnMouseDown(MouseEventArgs e) { if (e.Button == MouseButtons.Left) { animator.Press(); Invalidate(); } base.OnMouseDown(e); }
        protected override void OnMouseUp(MouseEventArgs e) { animator.Release(); Invalidate(); base.OnMouseUp(e); }
        protected override void OnGotFocus(EventArgs e) { Invalidate(); base.OnGotFocus(e); }
        protected override void OnLostFocus(EventArgs e) { Invalidate(); base.OnLostFocus(e); }
        protected override void OnKeyDown(KeyEventArgs e)
        {
            if (e.KeyCode == Keys.Space || e.KeyCode == Keys.Enter) { Checked = !Checked; e.Handled = true; return; }
            base.OnKeyDown(e);
        }

        protected override void Dispose(bool disposing)
        {
            if (disposing) { animator.Dispose(); textFont.Dispose(); }
            base.Dispose(disposing);
        }

        protected override void OnPaint(PaintEventArgs e)
        {
            OnPaintBackground(e);
            Graphics g = e.Graphics;
            g.SmoothingMode = SmoothingMode.AntiAlias;
            g.PixelOffsetMode = PixelOffsetMode.HighQuality;
            g.TextRenderingHint = TextRenderingHint.ClearTypeGridFit;

            float s = animator.Scale;
            if (s != 1f)
            {
                g.TranslateTransform(Width / 2f, Height / 2f);
                g.ScaleTransform(s, s);
                g.TranslateTransform(-Width / 2f, -Height / 2f);
            }

            Rectangle rect = new Rectangle(0, 0, Width - 1, Height - 1);
            Color top = isHovered ? UiTheme.GlassTopHover : UiTheme.GlassTop;
            Color bottom = isHovered ? UiTheme.GlassBottomHover : UiTheme.GlassBottom;
            Color et = isHovered ? UiTheme.EdgeTopHover : UiTheme.EdgeTop;
            Color eb = isHovered ? UiTheme.EdgeBottomHover : UiTheme.EdgeBottom;

            using (GraphicsPath path = UiTheme.CreateRoundedPath(rect, 999))
            {
                using (LinearGradientBrush brush = UiTheme.CreateVerticalBrush(rect, top, bottom)) g.FillPath(brush, path);
                using (LinearGradientBrush edge = UiTheme.CreateVerticalBrush(rect, et, eb))
                using (Pen pen = new Pen(edge, 1.25f)) { pen.Alignment = PenAlignment.Center; g.DrawPath(pen, path); }
                UiTheme.DrawTopHighlight(g, rect, 999, et);
            }

            int padX = 8, trackW = 24, trackH = 14, gap = 4;
            Rectangle track = new Rectangle(Width - padX - trackW, (Height - trackH) / 2, trackW, trackH);
            using (GraphicsPath trackPath = UiTheme.CreateRoundedPath(track, 999))
            {
                if (isChecked)
                {
                    using (LinearGradientBrush trackBrush = new LinearGradientBrush(new Rectangle(track.X, track.Y, track.Width + 1, track.Height + 1), UiTheme.FreshTop, UiTheme.FreshBottom, LinearGradientMode.Horizontal))
                        g.FillPath(trackBrush, trackPath);
                }
                else
                {
                    using (SolidBrush trackBrush = new SolidBrush(UiTheme.ToggleTrackOff)) g.FillPath(trackBrush, trackPath);
                }
            }
            int knobSize = trackH - 4;
            int knobX = isChecked ? track.Right - knobSize - 2 : track.X + 2;
            Rectangle knob = new Rectangle(knobX, track.Y + 2, knobSize, knobSize);
            using (SolidBrush knobBrush = new SolidBrush(isChecked ? Color.White : Color.FromArgb(190, 205, 225))) g.FillEllipse(knobBrush, knob);

            Rectangle textRect = new Rectangle(padX, 0, Math.Max(10, track.X - padX - gap), Height - 1);
            TextRenderer.DrawText(g, Text, textFont, textRect, UiTheme.TextPrimary, TextFormatFlags.Left | TextFormatFlags.VerticalCenter | TextFormatFlags.NoPrefix | TextFormatFlags.EndEllipsis);

            if (Focused && ShowFocusCues)
            {
                Rectangle focusRect = Rectangle.Inflate(rect, -4, -4);
                ControlPaint.DrawFocusRectangle(g, focusRect, Color.White, Color.FromArgb(0, 0, 0));
            }
        }
    }

    public class ProcItem
    {
        public int Pid { get; set; }
        public string Name { get; set; }
        public string Title { get; set; }
        public double Cpu { get; set; }
        public double Gpu { get; set; }
        public bool IsSuspended { get; set; }
        public DateTime SuspendedAt { get; set; }
        public IntPtr SavedWindowHandle { get; set; }
        public List<IntPtr> SavedWindowHandles { get; set; }
    }

    public class ProcessRowButton : Button
    {
        public ProcItem Item { get; set; }
        public int RowIndex { get; set; }
        public int CornerRadius { get; set; }
        private bool isHovered, isPressed;
        private Font subFont, metricFont, metricSubFont;
        private readonly PressAnimator animator;

        public ProcessRowButton()
        {
            SetStyle(ControlStyles.UserPaint | ControlStyles.AllPaintingInWmPaint | ControlStyles.OptimizedDoubleBuffer | ControlStyles.ResizeRedraw | ControlStyles.SupportsTransparentBackColor, true);
            BackColor = Color.Transparent;
            FlatStyle = FlatStyle.Flat;
            FlatAppearance.BorderSize = 0;
            Margin = new Padding(4, 4, 4, 4);
            Dock = DockStyle.Fill;
            Cursor = Cursors.Hand;
            CornerRadius = 18;
            Font = new Font("Microsoft YaHei UI", 14f, FontStyle.Bold);
            subFont = new Font("Microsoft YaHei UI", 10.5f, FontStyle.Regular);
            metricFont = new Font("Microsoft YaHei UI", 15.5f, FontStyle.Bold);
            metricSubFont = new Font("Microsoft YaHei UI", 10f, FontStyle.Bold);
            animator = new PressAnimator(new Action(delegate { Invalidate(); }));
            animator.PressedScale = 0.96f;
        }

        protected override void Dispose(bool disposing)
        {
            if (disposing)
            {
                if (subFont != null) subFont.Dispose();
                if (metricFont != null) metricFont.Dispose();
                if (metricSubFont != null) metricSubFont.Dispose();
                animator.Dispose();
            }
            base.Dispose(disposing);
        }

        protected override void OnMouseEnter(EventArgs e) { isHovered = true; Invalidate(); base.OnMouseEnter(e); }
        protected override void OnMouseLeave(EventArgs e) { isHovered = false; isPressed = false; animator.Release(); Invalidate(); base.OnMouseLeave(e); }
        protected override void OnMouseDown(MouseEventArgs e) { if (e.Button == MouseButtons.Left) { isPressed = true; animator.Press(); Invalidate(); } base.OnMouseDown(e); }
        protected override void OnMouseUp(MouseEventArgs e) { isPressed = false; animator.Release(); Invalidate(); base.OnMouseUp(e); }

        protected override void OnPaint(PaintEventArgs e)
        {
            // 先用父级渐变底清空整块矩形，半透明玻璃卡片才不会透出上一帧残影
            OnPaintBackground(e);
            Graphics g = e.Graphics;
            g.SmoothingMode = SmoothingMode.AntiAlias;
            g.PixelOffsetMode = PixelOffsetMode.HighQuality;
            g.TextRenderingHint = TextRenderingHint.ClearTypeGridFit;

            float scale = animator.Scale;
            if (scale != 1f)
            {
                g.TranslateTransform(Width / 2f, Height / 2f);
                g.ScaleTransform(scale, scale);
                g.TranslateTransform(-Width / 2f, -Height / 2f);
            }

            Color fillTop, fillBottom, edgeTop, edgeBottom;
            Color nameColor, subColor, gpuColor, cpuColor;
            bool hasItem = Item != null;

            if (!hasItem)
            {
                fillTop = UiTheme.EmptyCardTop;
                fillBottom = UiTheme.EmptyCardBottom;
                edgeTop = UiTheme.EmptyEdge;
                edgeBottom = UiTheme.EmptyEdge;
                nameColor = UiTheme.EmptyText;
                subColor = UiTheme.EmptyText;
                gpuColor = UiTheme.EmptyText;
                cpuColor = UiTheme.EmptyText;
            }
            else if (Item.IsSuspended)
            {
                fillTop = isPressed ? UiTheme.FrozenTopPressed : (isHovered ? UiTheme.FrozenTopHover : UiTheme.FrozenTop);
                fillBottom = isPressed ? UiTheme.FrozenBottomPressed : (isHovered ? UiTheme.FrozenBottomHover : UiTheme.FrozenBottom);
                edgeTop = UiTheme.FrozenEdgeTop;
                edgeBottom = UiTheme.FrozenEdgeBottom;
                nameColor = Color.White;
                subColor = UiTheme.FrozenSubText;
                gpuColor = UiTheme.FrozenGpuText;
                cpuColor = UiTheme.FrozenCpuText;
            }
            else
            {
                fillTop = isPressed ? UiTheme.CardTopPressed : (isHovered ? UiTheme.CardTopHover : UiTheme.CardTop);
                fillBottom = isPressed ? UiTheme.CardBottomPressed : (isHovered ? UiTheme.CardBottomHover : UiTheme.CardBottom);
                edgeTop = isHovered ? UiTheme.CardEdgeTopHover : UiTheme.CardEdgeTop;
                edgeBottom = isHovered ? UiTheme.CardEdgeBottomHover : UiTheme.CardEdgeBottom;
                nameColor = UiTheme.TextPrimary;
                subColor = UiTheme.TextSecondary;
                gpuColor = UiTheme.GpuText;
                cpuColor = UiTheme.CpuText;
            }

            Rectangle cardRect = new Rectangle(0, 0, Width - 1, Height - 1);
            using (GraphicsPath cardPath = UiTheme.CreateRoundedPath(cardRect, CornerRadius))
            {
                using (LinearGradientBrush fill = UiTheme.CreateVerticalBrush(cardRect, fillTop, fillBottom)) g.FillPath(fill, cardPath);
                using (LinearGradientBrush edge = UiTheme.CreateVerticalBrush(cardRect, edgeTop, edgeBottom))
                using (Pen pen = new Pen(edge, 1.25f)) { pen.Alignment = PenAlignment.Center; g.DrawPath(pen, cardPath); }
                if (hasItem) UiTheme.DrawTopHighlight(g, cardRect, CornerRadius, edgeTop);
            }

            if (!hasItem)
            {
                TextRenderer.DrawText(g, "—", Font, ClientRectangle, UiTheme.EmptyText, TextFormatFlags.HorizontalCenter | TextFormatFlags.VerticalCenter);
                return;
            }

            int w = Width, h = Height, halfH = h / 2;
            // 列宽与表头严格对齐：进程名字 62% | GPU 19% | CPU 19%
            int col1W = (int)(w * 0.62);
            int col2W = (int)(w * 0.19);
            int col3W = w - col1W - col2W;

            using (Pen sep = new Pen(UiTheme.Separator, 1))
            {
                g.DrawLine(sep, col1W, 16, col1W, h - 16);
                g.DrawLine(sep, col1W + col2W, 16, col1W + col2W, h - 16);
            }

            string rawTitle = string.IsNullOrWhiteSpace(Item.Title) ? "" : Item.Title.Trim();
            string mainText = Item.IsSuspended
                ? string.Format("⏸ [已暂停] {0}", Item.Name)
                : string.Format("▶ [{0:00}] {1}", RowIndex + 1, Item.Name);
            string subText = Item.IsSuspended
                ? (string.IsNullOrEmpty(rawTitle) ? string.Format("点击恢复运行 · PID: {0}", Item.Pid) : string.Format("点击恢复 · {0} (PID: {1})", rawTitle, Item.Pid))
                : rawTitle;

            int padLeft = 22;
            int textW = Math.Max(40, col1W - padLeft - 14);
            if (!string.IsNullOrEmpty(subText))
            {
                Rectangle rMain = new Rectangle(padLeft, 6, textW, Math.Max(20, halfH - 8));
                Rectangle rSub = new Rectangle(padLeft + 24, halfH + 4, Math.Max(40, textW - 24), Math.Max(18, halfH - 12));
                TextRenderer.DrawText(g, mainText, Font, rMain, nameColor, TextFormatFlags.Left | TextFormatFlags.Bottom | TextFormatFlags.EndEllipsis | TextFormatFlags.NoPrefix);
                TextRenderer.DrawText(g, subText, subFont, rSub, subColor, TextFormatFlags.Left | TextFormatFlags.Top | TextFormatFlags.EndEllipsis | TextFormatFlags.NoPrefix);
            }
            else
            {
                TextRenderer.DrawText(g, mainText, Font, new Rectangle(padLeft, 0, textW, h), nameColor, TextFormatFlags.Left | TextFormatFlags.VerticalCenter | TextFormatFlags.EndEllipsis | TextFormatFlags.NoPrefix);
            }

            // GPU 在前，CPU 在后
            Rectangle rectGpu = new Rectangle(col1W + 2, 0, col2W - 4, h);
            Rectangle rectCpu = new Rectangle(col1W + col2W + 2, 0, col3W - 4, h);

            if (Item.IsSuspended)
            {
                Rectangle rGpuTop = new Rectangle(rectGpu.X, 4, rectGpu.Width, Math.Max(20, halfH - 6));
                Rectangle rGpuBot = new Rectangle(rectGpu.X, halfH + 2, rectGpu.Width, Math.Max(18, halfH - 10));
                Rectangle rCpuTop = new Rectangle(rectCpu.X, 4, rectCpu.Width, Math.Max(20, halfH - 6));
                Rectangle rCpuBot = new Rectangle(rectCpu.X, halfH + 2, rectCpu.Width, Math.Max(18, halfH - 10));
                TextRenderer.DrawText(g, "0.0%", metricFont, rGpuTop, gpuColor, TextFormatFlags.HorizontalCenter | TextFormatFlags.Bottom);
                TextRenderer.DrawText(g, "已冻结", metricSubFont, rGpuBot, subColor, TextFormatFlags.HorizontalCenter | TextFormatFlags.Top);
                TextRenderer.DrawText(g, "0.0%", metricFont, rCpuTop, cpuColor, TextFormatFlags.HorizontalCenter | TextFormatFlags.Bottom);
                TextRenderer.DrawText(g, "已冻结", metricSubFont, rCpuBot, subColor, TextFormatFlags.HorizontalCenter | TextFormatFlags.Top);
            }
            else
            {
                TextRenderer.DrawText(g, string.Format("{0:0.0}%", Item.Gpu), metricFont, rectGpu, gpuColor, TextFormatFlags.HorizontalCenter | TextFormatFlags.VerticalCenter);
                TextRenderer.DrawText(g, string.Format("{0:0.0}%", Item.Cpu), metricFont, rectCpu, cpuColor, TextFormatFlags.HorizontalCenter | TextFormatFlags.VerticalCenter);
            }
        }
    }

    public class MainForm : Form
    {
        [DllImport("ntdll.dll", PreserveSig = false)] public static extern void NtSuspendProcess(IntPtr processHandle);
        [DllImport("ntdll.dll", PreserveSig = false)] public static extern void NtResumeProcess(IntPtr processHandle);
        [DllImport("kernel32.dll", SetLastError = true)] public static extern IntPtr OpenProcess(uint processAccess, bool bInheritHandle, int processId);
        [DllImport("kernel32.dll", SetLastError = true)] [return: MarshalAs(UnmanagedType.Bool)] public static extern bool CloseHandle(IntPtr hObject);
        [DllImport("user32.dll")] private static extern bool ShowWindowAsync(IntPtr hWnd, int nCmdShow);
        [DllImport("user32.dll")] private static extern bool SetForegroundWindow(IntPtr hWnd);
        [DllImport("user32.dll")] private static extern bool EnumThreadWindows(int dwThreadId, EnumThreadDelegate lpfn, IntPtr lParam);
        private delegate bool EnumThreadDelegate(IntPtr hWnd, IntPtr lParam);
        [DllImport("user32.dll")] private static extern bool IsWindowVisible(IntPtr hWnd);
        [DllImport("user32.dll", SetLastError = true)] private static extern bool RegisterHotKey(IntPtr hWnd, int id, uint fsModifiers, uint vk);
        [DllImport("user32.dll", SetLastError = true)] private static extern bool UnregisterHotKey(IntPtr hWnd, int id);
        [DllImport("user32.dll")] private static extern void keybd_event(byte bVk, byte bScan, uint dwFlags, UIntPtr dwExtraInfo);
        [DllImport("user32.dll", CharSet = CharSet.Auto)] public static extern uint RegisterWindowMessage(string lpString);
        [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr hWnd, uint msg, IntPtr wParam, IntPtr lParam);
        [DllImport("user32.dll")] private static extern bool DestroyIcon(IntPtr hIcon);
        [DllImport("shell32.dll", CharSet = CharSet.Unicode)]
        private static extern uint ExtractIconEx(string lpszFile, int nIconIndex, IntPtr[] phiconLarge, IntPtr[] phiconSmall, uint nIcons);
        [DllImport("advapi32.dll", ExactSpelling = true, SetLastError = true)] private static extern bool OpenProcessToken(IntPtr h, int acc, ref IntPtr phtok);
        [DllImport("advapi32.dll", SetLastError = true)] private static extern bool LookupPrivilegeValue(string host, string name, ref long pluid);
        [DllImport("advapi32.dll", ExactSpelling = true, SetLastError = true)] private static extern bool AdjustTokenPrivileges(IntPtr htok, bool disall, ref TOKEN_PRIVILEGES newst, int len, IntPtr prev, IntPtr relen);

        [StructLayout(LayoutKind.Sequential, Pack = 1)]
        private struct TOKEN_PRIVILEGES { public int PrivilegeCount; public long Luid; public int Attributes; }

        private const uint PROCESS_SUSPEND_RESUME = 0x0800;
        private const int SW_SHOWMINIMIZED = 2, SW_RESTORE = 9;
        private const int WM_HOTKEY = 0x0312, HOTKEY_ID = 0x5247;
        private const uint MOD_ALT = 0x0001, MOD_CONTROL = 0x0002, MOD_SHIFT = 0x0004, MOD_NOREPEAT = 0x4000;
        private const byte VK_LWIN = 0x5B, VK_TAB = 0x09;
        private const uint KEYEVENTF_KEYUP = 0x0002;
        private const int MaxDisplayRows = 5;

        public static readonly uint WM_SHOW_SELF = RegisterWindowMessage("ROG_ProcessFreezer_ShowExistingInstance");

        private ProcessRowButton[] procButtons = new ProcessRowButton[MaxDisplayRows];
        private RoundedButton headerNameBtn, headerGpuBtn, headerCpuBtn, hotkeyBtn;
        private CapsuleToggle topMostCheck;
        private System.Windows.Forms.Timer refreshTimer;
        private NotifyIcon trayIcon;
        private Bitmap backdropBitmap;
        private bool isRealExit, startMinimized, isHotkeyRegistered, isRecordingHotkey, isHotkeyProcessing, isUpdating;

        // 默认按 GPU 降序排序
        private SortColumn currentSortColumn = SortColumn.Gpu;
        private bool sortDescending = true;

        // 全局热键配置（默认 Ctrl+Shift+F11，点击可自定义并保存至同目录 hotkey.cfg）
        private uint hotkeyMods = MOD_CONTROL | MOD_SHIFT;
        private uint hotkeyVk = (uint)Keys.F11;
        private string hotkeyText = "Ctrl+Shift+F11";
        private string hotkeyConfigPath;

        private readonly int selfPid;
        private readonly object stateLock = new object();
        private readonly SemaphoreSlim sampleLock = new SemaphoreSlim(1, 1);

        private Dictionary<int, ProcItem> suspendedProcs = new Dictionary<int, ProcItem>();
        private Dictionary<int, TimeSpan> lastCpuTimes = new Dictionary<int, TimeSpan>();
        private DateTime lastSampleTime = DateTime.MinValue;
        private List<ProcItem> currentDisplayList = new List<ProcItem>();

        private HashSet<string> whitelist = new HashSet<string>(StringComparer.OrdinalIgnoreCase)
        {
            "Idle", "System", "Registry", "smss", "csrss", "wininit", "services", "lsass",
            "svchost", "fontdrvhost", "winlogon", "dwm", "explorer", "taskmgr",
            "ROG_ProcessFreezer", "ROG_ProcessFreezer-v2", "ROG_ProcessFreezer-v3",
            "SearchHost", "StartMenuExperienceHost", "ShellExperienceHost", "TextInputHost",
            "ArmouryCrate", "ArmouryCrate.UserSessionHelper", "ArmouryCrate.Service", "AcPowerNotification"
        };

        // 从系统 shell32.dll 加载指定图标（27 = 红色禁止标志）
        private static Icon LoadShell32Icon(int iconIndex)
        {
            try
            {
                string shell32 = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.System), "shell32.dll");
                IntPtr[] large = new IntPtr[1];
                IntPtr[] small = new IntPtr[1];
                uint extracted = ExtractIconEx(shell32, iconIndex, large, small, 1);
                if (extracted > 0 && large[0] != IntPtr.Zero)
                {
                    Icon copy;
                    using (Icon temp = Icon.FromHandle(large[0])) { copy = (Icon)temp.Clone(); }
                    DestroyIcon(large[0]);
                    if (small[0] != IntPtr.Zero) DestroyIcon(small[0]);
                    return copy;
                }
                if (small[0] != IntPtr.Zero) DestroyIcon(small[0]);
            }
            catch { }
            return SystemIcons.Shield;
        }

        public MainForm(bool minimizedOnStart)
        {
            selfPid = Process.GetCurrentProcess().Id;
            startMinimized = minimizedOnStart;
            hotkeyConfigPath = Path.Combine(AppDomain.CurrentDomain.BaseDirectory, "hotkey.cfg");

            EnableDebugPrivilege();
            LoadHotkeyConfig();

            int maxH = Screen.PrimaryScreen != null ? Math.Max(560, Screen.PrimaryScreen.WorkingArea.Height - 40) : 780;
            Text = "ROG 掌机进程冻结助手";
            Size = new Size(760, Math.Min(780, maxH));
            MinimumSize = new Size(640, 520);
            StartPosition = FormStartPosition.CenterScreen;
            BackColor = UiTheme.BackdropBottom;
            ForeColor = UiTheme.TextPrimary;
            DoubleBuffered = true;
            FormBorderStyle = FormBorderStyle.Sizable;
            MaximizeBox = false;
            TopMost = false; // 默认不置顶
            KeyPreview = true;
            Icon = LoadShell32Icon(27);

            ContextMenuStrip trayMenu = new ContextMenuStrip();
            trayMenu.Items.Add("显示主窗口", null, (s, e) => RestoreFromTray());
            ToolStripMenuItem autoStartItem = new ToolStripMenuItem("开机自启动");
            autoStartItem.Checked = IsAutoStartEnabled();
            autoStartItem.Click += delegate
            {
                bool target = !autoStartItem.Checked;
                if (SetAutoStart(target)) autoStartItem.Checked = target;
            };
            trayMenu.Items.Add(autoStartItem);
            trayMenu.Items.Add("全部恢复运行（手动）", null, (s, e) => ResumeAllProcesses());
            trayMenu.Items.Add(new ToolStripSeparator());
            trayMenu.Items.Add("彻底退出程序", null, (s, e) => { isRealExit = true; Application.Exit(); });

            trayIcon = new NotifyIcon { Icon = LoadShell32Icon(27), Text = "ROG 进程冻结助手 (后台休眠 · 热键待命)", ContextMenuStrip = trayMenu, Visible = true };
            trayIcon.MouseClick += (s, e) => { if (e.Button == MouseButtons.Left) RestoreFromTray(); };

            // 顶部悬浮胶囊 Dock：任务视图 + 全部恢复 靠左；快捷键靠右；置顶胶囊开关最右；背景为深空渐变，不铺实心色块
            TableLayoutPanel topPanel = new TableLayoutPanel
            {
                Dock = DockStyle.Top, Height = 60, RowCount = 1, ColumnCount = 5,
                BackColor = Color.Transparent, Padding = new Padding(12, 11, 12, 11)
            };
            topPanel.ColumnStyles.Add(new ColumnStyle(SizeType.Percent, 30f));
            topPanel.ColumnStyles.Add(new ColumnStyle(SizeType.Percent, 30f));
            topPanel.ColumnStyles.Add(new ColumnStyle(SizeType.Percent, 2f));
            topPanel.ColumnStyles.Add(new ColumnStyle(SizeType.Percent, 26f));
            topPanel.ColumnStyles.Add(new ColumnStyle(SizeType.Percent, 12f));

            topMostCheck = new CapsuleToggle
            {
                Text = "置顶", Checked = false, Dock = DockStyle.Fill,
                Margin = new Padding(6, 0, 0, 0)
            };
            topMostCheck.CheckedChanged += delegate { TopMost = topMostCheck.Checked; };

            hotkeyBtn = new RoundedButton
            {
                Text = hotkeyText, Dock = DockStyle.Fill, Margin = new Padding(4, 0, 4, 0),
                ForeColor = UiTheme.TextPrimary,
                Font = new Font("Microsoft YaHei UI", 10f, FontStyle.Bold),
                TextAlign = ContentAlignment.MiddleCenter, CornerRadius = 999
            };
            ApplyGlassCapsule(hotkeyBtn);
            hotkeyBtn.Click += delegate { StartHotkeyRecording(); };

            RoundedButton taskViewBtn = new RoundedButton
            {
                Text = "任务视图", Dock = DockStyle.Fill, Margin = new Padding(4, 0, 4, 0),
                ForeColor = UiTheme.TextPrimary,
                Font = new Font("Microsoft YaHei UI", 10.5f, FontStyle.Bold),
                TextAlign = ContentAlignment.MiddleCenter, CornerRadius = 999
            };
            ApplyGlassCapsule(taskViewBtn);
            taskViewBtn.Click += delegate { OpenTaskView(); };

            RoundedButton resumeAllBtn = new RoundedButton
            {
                Text = "全部恢复", Dock = DockStyle.Fill, Margin = new Padding(4, 0, 4, 0),
                ForeColor = Color.White, TextShadow = true,
                Font = new Font("Microsoft YaHei UI", 10.5f, FontStyle.Bold),
                TextAlign = ContentAlignment.MiddleCenter, CornerRadius = 999
            };
            ApplyPrimaryCapsule(resumeAllBtn);
            resumeAllBtn.Click += delegate { ResumeAllProcesses(); };

            topPanel.Controls.Add(taskViewBtn, 0, 0);
            topPanel.Controls.Add(resumeAllBtn, 1, 0);
            topPanel.Controls.Add(hotkeyBtn, 3, 0);
            topPanel.Controls.Add(topMostCheck, 4, 0);

            // 分栏排序胶囊：进程名字 (62%) | GPU (19%) | CPU (19%)；选中列为蓝紫渐变描边玻璃胶囊
            TableLayoutPanel headerGrid = new TableLayoutPanel
            {
                Dock = DockStyle.Top, Height = 50, RowCount = 1, ColumnCount = 3,
                BackColor = Color.Transparent, Padding = new Padding(12, 4, 12, 8)
            };
            headerGrid.ColumnStyles.Add(new ColumnStyle(SizeType.Percent, 62f));
            headerGrid.ColumnStyles.Add(new ColumnStyle(SizeType.Percent, 19f));
            headerGrid.ColumnStyles.Add(new ColumnStyle(SizeType.Percent, 19f));

            headerNameBtn = CreateHeaderButton("进程名字", ContentAlignment.MiddleLeft);
            headerGpuBtn = CreateHeaderButton("GPU", ContentAlignment.MiddleCenter);
            headerCpuBtn = CreateHeaderButton("CPU", ContentAlignment.MiddleCenter);
            headerNameBtn.Click += delegate { OnHeaderClick(SortColumn.Name); };
            headerGpuBtn.Click += delegate { OnHeaderClick(SortColumn.Gpu); };
            headerCpuBtn.Click += delegate { OnHeaderClick(SortColumn.Cpu); };
            headerGrid.Controls.Add(headerNameBtn, 0, 0);
            headerGrid.Controls.Add(headerGpuBtn, 1, 0);
            headerGrid.Controls.Add(headerCpuBtn, 2, 0);

            // 5 行大尺寸触屏进程列表（烟熏玻璃大圆角卡片，直接浮在深空渐变底上）
            TableLayoutPanel grid = new TableLayoutPanel
            {
                Dock = DockStyle.Fill, RowCount = MaxDisplayRows, ColumnCount = 1,
                BackColor = Color.Transparent,
                Padding = new Padding(12, 4, 12, 12)
            };
            for (int i = 0; i < MaxDisplayRows; i++)
            {
                grid.RowStyles.Add(new RowStyle(SizeType.Percent, 20f));
                ProcessRowButton btn = new ProcessRowButton { RowIndex = i, Margin = new Padding(0, 5, 0, 5), CornerRadius = 18 };
                btn.Click += ProcButton_Click;
                procButtons[i] = btn;
                grid.Controls.Add(btn, 0, i);
            }

            Controls.Add(grid);
            Controls.Add(headerGrid);
            Controls.Add(topPanel);
            UpdateHeaderButtonsUI();

            refreshTimer = new System.Windows.Forms.Timer { Interval = 2500 };
            refreshTimer.Tick += async (s, e) => await RefreshProcessListAsync();

            Load += async (s, e) =>
            {
                if (startMinimized) EnterSleepMode();
                else { refreshTimer.Start(); await RefreshProcessListAsync(); }
            };
            Resize += async (s, e) =>
            {
                if (WindowState == FormWindowState.Minimized) refreshTimer.Stop();
                else if (Visible) { refreshTimer.Start(); await RefreshProcessListAsync(); }
            };
            Deactivate += delegate { if (isRecordingHotkey) CancelHotkeyRecording(); };

            // 关闭窗口或无操作关闭时仅隐藏到托盘且不解冻；彻底退出、关机注销等场景释放全部已冻结进程
            FormClosing += (s, e) =>
            {
                if (!isRealExit && e.CloseReason == CloseReason.UserClosing)
                {
                    e.Cancel = true;
                    EnterSleepMode();
                    return;
                }
                ResumeAllProcessesSync();
                UnregisterCurrentHotkey();
                trayIcon.Visible = false;
                trayIcon.Dispose();
            };
        }

        // 开机自启动：写入当前用户注册表 Run 键，登录后以 --minimized 静默启动到托盘
        private const string AutoStartRegistryPath = @"Software\Microsoft\Windows\CurrentVersion\Run";
        private const string AutoStartValueName = "ROG_ProcessFreezer-v3";

        private static string AutoStartCommand()
        {
            return "\"" + Application.ExecutablePath + "\" --minimized";
        }

        private static bool IsAutoStartEnabled()
        {
            try
            {
                using (Microsoft.Win32.RegistryKey key = Microsoft.Win32.Registry.CurrentUser.OpenSubKey(AutoStartRegistryPath, false))
                {
                    if (key == null) return false;
                    object value = key.GetValue(AutoStartValueName);
                    string command = value as string;
                    return command != null && command.Trim().Equals(AutoStartCommand(), StringComparison.OrdinalIgnoreCase);
                }
            }
            catch { return false; }
        }

        private static bool SetAutoStart(bool enabled)
        {
            try
            {
                using (Microsoft.Win32.RegistryKey key = Microsoft.Win32.Registry.CurrentUser.CreateSubKey(AutoStartRegistryPath))
                {
                    if (key == null) return false;
                    if (enabled) key.SetValue(AutoStartValueName, AutoStartCommand(), Microsoft.Win32.RegistryValueKind.String);
                    else key.DeleteValue(AutoStartValueName, false);
                    return true;
                }
            }
            catch { return false; }
        }

        // 深色玻璃胶囊（烟熏通透底 + 1px 渐变高光边）
        private static void ApplyGlassCapsule(RoundedButton btn)
        {
            btn.FillTop = UiTheme.GlassTop; btn.FillBottom = UiTheme.GlassBottom;
            btn.HoverFillTop = UiTheme.GlassTopHover; btn.HoverFillBottom = UiTheme.GlassBottomHover;
            btn.PressedFillTop = UiTheme.GlassTopPressed; btn.PressedFillBottom = UiTheme.GlassBottomPressed;
            btn.EdgeTop = UiTheme.EdgeTop; btn.EdgeBottom = UiTheme.EdgeBottom;
            btn.HoverEdgeTop = UiTheme.EdgeTopHover; btn.HoverEdgeBottom = UiTheme.EdgeBottomHover;
            btn.PressedEdgeTop = UiTheme.EdgeTopHover; btn.PressedEdgeBottom = UiTheme.EdgeBottomHover;
            btn.Invalidate();
        }

        // 主操作胶囊：晴空电蓝双色渐变 + 顶部半透明白高光 + 锐利白字
        private static void ApplyPrimaryCapsule(RoundedButton btn)
        {
            btn.FillTop = UiTheme.PrimaryTop; btn.FillBottom = UiTheme.PrimaryBottom;
            btn.HoverFillTop = UiTheme.PrimaryTopHover; btn.HoverFillBottom = UiTheme.PrimaryBottomHover;
            btn.PressedFillTop = UiTheme.PrimaryTopPressed; btn.PressedFillBottom = UiTheme.PrimaryBottomPressed;
            btn.EdgeTop = Color.FromArgb(150, 255, 255, 255); btn.EdgeBottom = Color.FromArgb(30, 255, 255, 255);
            btn.HoverEdgeTop = Color.FromArgb(200, 255, 255, 255); btn.HoverEdgeBottom = Color.FromArgb(50, 255, 255, 255);
            btn.PressedEdgeTop = Color.FromArgb(110, 255, 255, 255); btn.PressedEdgeBottom = Color.FromArgb(24, 255, 255, 255);
            btn.Invalidate();
        }

        // 暖阳橙 -> 蜜桃红渐变胶囊：用于录制热键等提醒状态
        private static void ApplyWarmCapsule(RoundedButton btn)
        {
            btn.FillTop = UiTheme.WarmTop; btn.FillBottom = UiTheme.WarmBottom;
            btn.HoverFillTop = Color.FromArgb(255, 173, 88); btn.HoverFillBottom = Color.FromArgb(255, 125, 125);
            btn.PressedFillTop = UiTheme.WarmTopPressed; btn.PressedFillBottom = UiTheme.WarmBottomPressed;
            btn.EdgeTop = Color.FromArgb(150, 255, 255, 255); btn.EdgeBottom = Color.FromArgb(30, 255, 255, 255);
            btn.HoverEdgeTop = Color.FromArgb(200, 255, 255, 255); btn.HoverEdgeBottom = Color.FromArgb(50, 255, 255, 255);
            btn.PressedEdgeTop = Color.FromArgb(110, 255, 255, 255); btn.PressedEdgeBottom = Color.FromArgb(24, 255, 255, 255);
            btn.Invalidate();
        }

        // 选中排序胶囊：蓝紫渐变描边 + 半透明彩底
        private static void ApplyActiveTabCapsule(RoundedButton btn)
        {
            btn.FillTop = UiTheme.ActiveFillTop; btn.FillBottom = UiTheme.ActiveFillBottom;
            btn.HoverFillTop = UiTheme.ActiveFillTopHover; btn.HoverFillBottom = UiTheme.ActiveFillBottomHover;
            btn.PressedFillTop = UiTheme.ActiveFillTopPressed; btn.PressedFillBottom = UiTheme.ActiveFillBottomPressed;
            btn.EdgeTop = UiTheme.ActiveEdgeTop; btn.EdgeBottom = UiTheme.ActiveEdgeBottom;
            btn.HoverEdgeTop = Color.FromArgb(255, 160, 215, 255); btn.HoverEdgeBottom = Color.FromArgb(235, 200, 175, 255);
            btn.PressedEdgeTop = UiTheme.ActiveEdgeTop; btn.PressedEdgeBottom = UiTheme.ActiveEdgeBottom;
            btn.Invalidate();
        }

        // 深空氛围底：深蓝紫渐变 + 蓝/紫/薄荷柔光，拒绝死黑
        private void EnsureBackdrop()
        {
            int w = Math.Max(1, ClientSize.Width), h = Math.Max(1, ClientSize.Height);
            if (backdropBitmap != null && backdropBitmap.Width == w && backdropBitmap.Height == h) return;
            if (backdropBitmap != null) { backdropBitmap.Dispose(); backdropBitmap = null; }
            Bitmap bmp = new Bitmap(w, h);
            using (Graphics g = Graphics.FromImage(bmp))
            {
                g.SmoothingMode = SmoothingMode.AntiAlias;
                Rectangle full = new Rectangle(0, 0, w, h);
                using (LinearGradientBrush bg = new LinearGradientBrush(new Rectangle(0, 0, w, h + 1), UiTheme.BackdropTop, UiTheme.BackdropBottom, LinearGradientMode.Vertical))
                    g.FillRectangle(bg, full);
                DrawGlow(g, new Rectangle(-w / 4, -h / 6, w, h / 2 + 40), UiTheme.GlowBlue, 105);
                DrawGlow(g, new Rectangle(w / 2, h / 3, (int)(w * 0.8), (int)(h * 0.62)), UiTheme.GlowPurple, 88);
                DrawGlow(g, new Rectangle(-w / 3, (int)(h * 0.62), (int)(w * 0.8), h / 2), UiTheme.GlowMint, 46);
            }
            backdropBitmap = bmp;
        }

        private static void DrawGlow(Graphics g, Rectangle rect, Color color, int centerAlpha)
        {
            if (rect.Width <= 1 || rect.Height <= 1) return;
            using (GraphicsPath path = new GraphicsPath())
            {
                path.AddEllipse(rect);
                using (PathGradientBrush glow = new PathGradientBrush(path))
                {
                    glow.CenterColor = Color.FromArgb(centerAlpha, color.R, color.G, color.B);
                    glow.SurroundColors = new Color[] { Color.FromArgb(0, color.R, color.G, color.B) };
                    glow.CenterPoint = new PointF(rect.X + rect.Width / 2f, rect.Y + rect.Height / 2f);
                    g.FillPath(glow, path);
                }
            }
        }

        protected override void OnPaintBackground(PaintEventArgs e)
        {
            EnsureBackdrop();
            if (backdropBitmap != null) e.Graphics.DrawImageUnscaled(backdropBitmap, 0, 0);
        }

        protected override void OnResize(EventArgs e)
        {
            base.OnResize(e);
            if (backdropBitmap != null && (backdropBitmap.Width != ClientSize.Width || backdropBitmap.Height != ClientSize.Height))
            {
                backdropBitmap.Dispose();
                backdropBitmap = null;
                Invalidate(true);
            }
        }

        protected override void OnFormClosed(FormClosedEventArgs e)
        {
            if (backdropBitmap != null) { backdropBitmap.Dispose(); backdropBitmap = null; }
            base.OnFormClosed(e);
        }

        private void EnableDebugPrivilege()
        {
            IntPtr hToken = IntPtr.Zero;
            try
            {
                using (Process cur = Process.GetCurrentProcess())
                {
                    if (OpenProcessToken(cur.Handle, 0x0028, ref hToken))
                    {
                        long luid = 0;
                        if (LookupPrivilegeValue(null, "SeDebugPrivilege", ref luid))
                        {
                            TOKEN_PRIVILEGES tp = new TOKEN_PRIVILEGES { PrivilegeCount = 1, Luid = luid, Attributes = 0x00000002 };
                            AdjustTokenPrivileges(hToken, false, ref tp, 0, IntPtr.Zero, IntPtr.Zero);
                        }
                    }
                }
            }
            catch { }
            finally { if (hToken != IntPtr.Zero) CloseHandle(hToken); }
        }

        protected override void OnHandleCreated(EventArgs e)
        {
            base.OnHandleCreated(e);
            if (!isRecordingHotkey) RegisterCurrentHotkey();
        }

        protected override void OnHandleDestroyed(EventArgs e)
        {
            UnregisterCurrentHotkey();
            base.OnHandleDestroyed(e);
        }

        protected override void WndProc(ref Message m)
        {
            if (m.Msg == WM_HOTKEY && m.WParam.ToInt32() == HOTKEY_ID)
            {
                if (!isRecordingHotkey && !isHotkeyProcessing) HandleHotkeyFreezeAsync();
                return;
            }
            if (WM_SHOW_SELF != 0 && (uint)m.Msg == WM_SHOW_SELF)
            {
                RestoreFromTray();
                return;
            }
            base.WndProc(ref m);
        }

        protected override bool ProcessCmdKey(ref Message msg, Keys keyData)
        {
            if (!isRecordingHotkey) return base.ProcessCmdKey(ref msg, keyData);

            Keys keyCode = keyData & Keys.KeyCode;
            Keys modifiers = keyData & Keys.Modifiers;

            if (keyCode == Keys.ControlKey || keyCode == Keys.ShiftKey || keyCode == Keys.Menu ||
                keyCode == Keys.LWin || keyCode == Keys.RWin ||
                keyCode == Keys.LControlKey || keyCode == Keys.RControlKey ||
                keyCode == Keys.LShiftKey || keyCode == Keys.RShiftKey ||
                keyCode == Keys.LMenu || keyCode == Keys.RMenu)
                return true;

            if (keyCode == Keys.Escape && modifiers == Keys.None)
            {
                CancelHotkeyRecording();
                return true;
            }

            uint newMods = 0;
            List<string> parts = new List<string>();
            if ((modifiers & Keys.Control) == Keys.Control) { newMods |= MOD_CONTROL; parts.Add("Ctrl"); }
            if ((modifiers & Keys.Shift) == Keys.Shift) { newMods |= MOD_SHIFT; parts.Add("Shift"); }
            if ((modifiers & Keys.Alt) == Keys.Alt) { newMods |= MOD_ALT; parts.Add("Alt"); }

            uint oldMods = hotkeyMods, oldVk = hotkeyVk;
            string oldText = hotkeyText;

            hotkeyMods = newMods;
            hotkeyVk = (uint)keyCode;
            parts.Add(FormatKeyName(keyCode));
            hotkeyText = string.Join("+", parts.ToArray());
            isRecordingHotkey = false;

            if (RegisterCurrentHotkey())
            {
                SaveHotkeyConfig();
                ResetHotkeyButtonStyle();
            }
            else
            {
                hotkeyMods = oldMods;
                hotkeyVk = oldVk;
                hotkeyText = oldText;
                RegisterCurrentHotkey();
                ResetHotkeyButtonStyle();
            }
            return true;
        }

        private string FormatKeyName(Keys key)
        {
            if (key >= Keys.D0 && key <= Keys.D9) return ((int)(key - Keys.D0)).ToString();
            if (key == Keys.Return) return "Enter";
            if (key == Keys.Next) return "PageDown";
            if (key == Keys.Prior) return "PageUp";
            return key.ToString();
        }

        private void StartHotkeyRecording()
        {
            if (isRecordingHotkey) { CancelHotkeyRecording(); return; }
            isRecordingHotkey = true;
            UnregisterCurrentHotkey();
            hotkeyBtn.Text = "请按下组合键...";
            ApplyWarmCapsule(hotkeyBtn);
            hotkeyBtn.ForeColor = Color.White;
            hotkeyBtn.TextShadow = true;
        }

        private void CancelHotkeyRecording()
        {
            isRecordingHotkey = false;
            RegisterCurrentHotkey();
            ResetHotkeyButtonStyle();
        }

        private void ResetHotkeyButtonStyle()
        {
            hotkeyBtn.Text = hotkeyText;
            hotkeyBtn.TextShadow = false;
            hotkeyBtn.ForeColor = UiTheme.TextPrimary;
            ApplyGlassCapsule(hotkeyBtn);
        }

        private bool RegisterCurrentHotkey()
        {
            UnregisterCurrentHotkey();
            if (!IsHandleCreated) return false;
            isHotkeyRegistered = RegisterHotKey(Handle, HOTKEY_ID, hotkeyMods | MOD_NOREPEAT, hotkeyVk);
            return isHotkeyRegistered;
        }

        private void UnregisterCurrentHotkey()
        {
            if (isHotkeyRegistered && IsHandleCreated)
            {
                try { UnregisterHotKey(Handle, HOTKEY_ID); } catch { }
            }
            isHotkeyRegistered = false;
        }

        private void LoadHotkeyConfig()
        {
            try
            {
                if (!File.Exists(hotkeyConfigPath)) return;
                string[] lines = File.ReadAllLines(hotkeyConfigPath, new UTF8Encoding(false));
                uint mods, vk;
                if (lines.Length >= 3 && uint.TryParse(lines[0].Trim(), out mods) && uint.TryParse(lines[1].Trim(), out vk) && vk > 0 && vk <= 0xFF)
                {
                    hotkeyMods = mods;
                    hotkeyVk = vk;
                    hotkeyText = string.IsNullOrEmpty(lines[2].Trim()) ? "Ctrl+Shift+F11" : lines[2].Trim();
                }
            }
            catch { }
        }

        private void SaveHotkeyConfig()
        {
            try
            {
                File.WriteAllText(hotkeyConfigPath, hotkeyMods + Environment.NewLine + hotkeyVk + Environment.NewLine + hotkeyText, new UTF8Encoding(false));
            }
            catch { }
        }

        private void OpenTaskView()
        {
            try
            {
                keybd_event(VK_LWIN, 0, 0, UIntPtr.Zero);
                keybd_event(VK_TAB, 0, 0, UIntPtr.Zero);
                keybd_event(VK_TAB, 0, KEYEVENTF_KEYUP, UIntPtr.Zero);
                keybd_event(VK_LWIN, 0, KEYEVENTF_KEYUP, UIntPtr.Zero);
            }
            catch { }
        }

        private void EnterSleepMode()
        {
            refreshTimer.Stop();
            WindowState = FormWindowState.Minimized;
            Hide();
        }

        private async void RestoreFromTray()
        {
            Show();
            WindowState = FormWindowState.Normal;
            Activate();
            refreshTimer.Start();
            await RefreshProcessListAsync();
        }

        private RoundedButton CreateHeaderButton(string text, ContentAlignment align)
        {
            RoundedButton btn = new RoundedButton
            {
                Text = text, Dock = DockStyle.Fill, Margin = new Padding(3, 0, 3, 0),
                Font = new Font("Microsoft YaHei UI", 10.5f, FontStyle.Bold), TextAlign = align,
                Padding = align == ContentAlignment.MiddleLeft ? new Padding(18, 0, 0, 0) : new Padding(0),
                CornerRadius = 999
            };
            return btn;
        }

        private void OnHeaderClick(SortColumn col)
        {
            if (currentSortColumn == col) sortDescending = !sortDescending;
            else { currentSortColumn = col; sortDescending = (col != SortColumn.Name); }
            UpdateHeaderButtonsUI();
            ApplySortAndUpdateUI();
        }

        private void UpdateHeaderButtonsUI()
        {
            string arrow = sortDescending ? " ▼" : " ▲";
            headerNameBtn.Text = "进程名字" + (currentSortColumn == SortColumn.Name ? arrow : "");
            headerGpuBtn.Text = "GPU" + (currentSortColumn == SortColumn.Gpu ? arrow : "");
            headerCpuBtn.Text = "CPU" + (currentSortColumn == SortColumn.Cpu ? arrow : "");
            StyleHeaderButton(headerNameBtn, currentSortColumn == SortColumn.Name);
            StyleHeaderButton(headerGpuBtn, currentSortColumn == SortColumn.Gpu);
            StyleHeaderButton(headerCpuBtn, currentSortColumn == SortColumn.Cpu);
        }

        private void StyleHeaderButton(RoundedButton btn, bool active)
        {
            if (active)
            {
                // 选中列 = 蓝紫渐变描边玻璃胶囊 + 白字，与唯一主操作按钮区分层级
                btn.ForeColor = Color.White;
                ApplyActiveTabCapsule(btn);
            }
            else
            {
                btn.ForeColor = Color.FromArgb(199, 211, 232);
                btn.FillTop = Color.FromArgb(132, 36, 48, 68);
                btn.FillBottom = Color.FromArgb(106, 20, 27, 41);
                btn.HoverFillTop = UiTheme.GlassTopHover;
                btn.HoverFillBottom = UiTheme.GlassBottomHover;
                btn.PressedFillTop = UiTheme.GlassTopPressed;
                btn.PressedFillBottom = UiTheme.GlassBottomPressed;
                btn.EdgeTop = Color.FromArgb(44, 255, 255, 255);
                btn.EdgeBottom = Color.FromArgb(12, 255, 255, 255);
                btn.HoverEdgeTop = UiTheme.EdgeTopHover;
                btn.HoverEdgeBottom = UiTheme.EdgeBottomHover;
                btn.PressedEdgeTop = UiTheme.EdgeTopHover;
                btn.PressedEdgeBottom = UiTheme.EdgeBottomHover;
            }
            btn.Invalidate();
        }

        private void ApplySortAndUpdateUI()
        {
            List<ProcItem> snap = currentDisplayList;
            if (snap == null || snap.Count == 0) return;
            var suspended = snap.Where(x => x.IsSuspended).OrderBy(x => x.SuspendedAt).ToList();
            var active = SortActiveEnumerable(snap.Where(x => !x.IsSuspended)).ToList();
            currentDisplayList = suspended.Concat(active).Take(MaxDisplayRows).ToList();
            UpdateButtonsUI(currentDisplayList);
        }

        private IEnumerable<ProcItem> SortActiveEnumerable(IEnumerable<ProcItem> list)
        {
            switch (currentSortColumn)
            {
                case SortColumn.Name:
                    return sortDescending
                        ? list.OrderByDescending(x => x.Name, StringComparer.OrdinalIgnoreCase).ThenByDescending(x => x.Gpu).ThenByDescending(x => x.Cpu)
                        : list.OrderBy(x => x.Name, StringComparer.OrdinalIgnoreCase).ThenByDescending(x => x.Gpu).ThenByDescending(x => x.Cpu);
                case SortColumn.Gpu:
                    return sortDescending
                        ? list.OrderByDescending(x => x.Gpu).ThenByDescending(x => x.Cpu)
                        : list.OrderBy(x => x.Gpu).ThenByDescending(x => x.Cpu);
                case SortColumn.Cpu:
                    return sortDescending
                        ? list.OrderByDescending(x => x.Cpu).ThenByDescending(x => x.Gpu)
                        : list.OrderBy(x => x.Cpu).ThenByDescending(x => x.Gpu);
                default:
                    return list;
            }
        }

        private ProcItem PickTopActiveTarget(List<ProcItem> active)
        {
            if (active == null || active.Count == 0) return null;
            return (currentSortColumn == SortColumn.Cpu
                ? active.OrderByDescending(x => x.Cpu).ThenByDescending(x => x.Gpu)
                : active.OrderByDescending(x => x.Gpu).ThenByDescending(x => x.Cpu)).FirstOrDefault();
        }

        // 热键逻辑：只冻结活动进程，连续按连续冻结，绝不自动解冻
        private async void HandleHotkeyFreezeAsync()
        {
            if (isHotkeyProcessing) return;
            isHotkeyProcessing = true;
            try
            {
                bool needFresh = !Visible || WindowState == FormWindowState.Minimized ||
                                 lastSampleTime == DateTime.MinValue || (DateTime.UtcNow - lastSampleTime).TotalMilliseconds > 2500;
                ProcItem target = null;
                if (needFresh)
                {
                    var sample = await Task.Run(() => SampleProcessesInternal(true));
                    target = PickTopActiveTarget(sample.ActiveList);
                    currentDisplayList = BuildDisplayList(sample.SuspendedList, sample.ActiveList);
                }
                else
                {
                    List<ProcItem> activeFromCurrent;
                    lock (stateLock)
                    {
                        activeFromCurrent = currentDisplayList.Where(x => !x.IsSuspended && !suspendedProcs.ContainsKey(x.Pid) && x.Pid != selfPid).ToList();
                    }
                    target = PickTopActiveTarget(activeFromCurrent);
                    if (target == null)
                    {
                        var sample = await Task.Run(() => SampleProcessesInternal(true));
                        target = PickTopActiveTarget(sample.ActiveList);
                        currentDisplayList = BuildDisplayList(sample.SuspendedList, sample.ActiveList);
                    }
                }

                if (target != null)
                {
                    if (SuspendProcess(target)) ApplySortAndUpdateUI();
                    var refreshed = await Task.Run(() => SampleProcessesInternal(false));
                    currentDisplayList = BuildDisplayList(refreshed.SuspendedList, refreshed.ActiveList);
                    UpdateButtonsUI(currentDisplayList);
                }
            }
            catch { }
            await Task.Delay(250);
            isHotkeyProcessing = false;
        }

        private async void ProcButton_Click(object sender, EventArgs e)
        {
            ProcessRowButton btn = sender as ProcessRowButton;
            if (btn == null || btn.Item == null) return;
            if (btn.Item.IsSuspended) ResumeProcess(btn.Item);
            else SuspendProcess(btn.Item);
            ApplySortAndUpdateUI();
            var refreshed = await Task.Run(() => SampleProcessesInternal(false));
            currentDisplayList = BuildDisplayList(refreshed.SuspendedList, refreshed.ActiveList);
            UpdateButtonsUI(currentDisplayList);
        }

        private List<IntPtr> GetProcessWindows(int pid)
        {
            List<IntPtr> windows = new List<IntPtr>();
            try
            {
                using (Process p = Process.GetProcessById(pid))
                {
                    if (p.MainWindowHandle != IntPtr.Zero) windows.Add(p.MainWindowHandle);
                    foreach (ProcessThread t in p.Threads)
                    {
                        EnumThreadWindows(t.Id, (hWnd, lParam) =>
                        {
                            if (IsWindowVisible(hWnd) && !windows.Contains(hWnd)) windows.Add(hWnd);
                            return true;
                        }, IntPtr.Zero);
                    }
                }
            }
            catch { }
            return windows;
        }

        private bool SuspendProcess(ProcItem item)
        {
            if (item == null || item.Pid == selfPid) return false;
            lock (stateLock) { if (suspendedProcs.ContainsKey(item.Pid)) return false; }

            List<IntPtr> minimizedWins = new List<IntPtr>();
            IntPtr hProc = IntPtr.Zero;
            try
            {
                hProc = OpenProcess(PROCESS_SUSPEND_RESUME, false, item.Pid);
                if (hProc == IntPtr.Zero)
                {
                    return false;
                }

                List<IntPtr> wins = GetProcessWindows(item.Pid);
                if (wins.Count > 0)
                {
                    foreach (IntPtr w in wins) { ShowWindowAsync(w, SW_SHOWMINIMIZED); minimizedWins.Add(w); }
                    Thread.Sleep(180);
                }

                NtSuspendProcess(hProc);
                item.IsSuspended = true;
                item.SuspendedAt = DateTime.UtcNow;
                item.Cpu = 0;
                item.Gpu = 0;
                item.SavedWindowHandles = minimizedWins;
                item.SavedWindowHandle = minimizedWins.Count > 0 ? minimizedWins[0] : item.SavedWindowHandle;

                lock (stateLock) { suspendedProcs[item.Pid] = item; }
                return true;
            }
            catch
            {
                foreach (IntPtr w in minimizedWins) { try { ShowWindowAsync(w, SW_RESTORE); } catch { } }
                return false;
            }
            finally { if (hProc != IntPtr.Zero) CloseHandle(hProc); }
        }

        private void ResumeProcess(ProcItem item)
        {
            if (item == null) return;
            IntPtr hProc = IntPtr.Zero;
            try
            {
                hProc = OpenProcess(PROCESS_SUSPEND_RESUME, false, item.Pid);
                if (hProc != IntPtr.Zero) NtResumeProcess(hProc);

                List<IntPtr> toRestore = new List<IntPtr>();
                if (item.SavedWindowHandles != null) toRestore.AddRange(item.SavedWindowHandles);
                if (item.SavedWindowHandle != IntPtr.Zero && !toRestore.Contains(item.SavedWindowHandle)) toRestore.Add(item.SavedWindowHandle);
                if (toRestore.Count == 0)
                {
                    try { using (Process p = Process.GetProcessById(item.Pid)) { if (p.MainWindowHandle != IntPtr.Zero) toRestore.Add(p.MainWindowHandle); } }
                    catch { }
                }

                for (int i = toRestore.Count - 1; i >= 0; i--) { try { ShowWindowAsync(toRestore[i], SW_RESTORE); } catch { } }
                if (toRestore.Count > 0) { try { SetForegroundWindow(toRestore[0]); } catch { } }

                item.IsSuspended = false;
                lock (stateLock) { suspendedProcs.Remove(item.Pid); }
            }
            catch
            {
                lock (stateLock) { suspendedProcs.Remove(item.Pid); }
            }
            finally { if (hProc != IntPtr.Zero) CloseHandle(hProc); }
        }

        // 仅由用户手动点击“全部恢复”或托盘菜单触发
        private async void ResumeAllProcesses()
        {
            List<ProcItem> snap;
            lock (stateLock) { snap = suspendedProcs.Values.ToList(); suspendedProcs.Clear(); }
            foreach (ProcItem item in snap)
            {
                IntPtr hProc = IntPtr.Zero;
                try
                {
                    hProc = OpenProcess(PROCESS_SUSPEND_RESUME, false, item.Pid);
                    if (hProc != IntPtr.Zero) NtResumeProcess(hProc);
                    if (item.SavedWindowHandles != null && item.SavedWindowHandles.Count > 0)
                        foreach (IntPtr w in item.SavedWindowHandles) ShowWindowAsync(w, SW_RESTORE);
                    else if (item.SavedWindowHandle != IntPtr.Zero)
                        ShowWindowAsync(item.SavedWindowHandle, SW_RESTORE);
                }
                catch { }
                finally { if (hProc != IntPtr.Zero) CloseHandle(hProc); }
            }
            var refreshed = await Task.Run(() => SampleProcessesInternal(false));
            currentDisplayList = BuildDisplayList(refreshed.SuspendedList, refreshed.ActiveList);
            UpdateButtonsUI(currentDisplayList);
        }

        // 退出 / 关机注销时的同步兜底：仅恢复全部已冻结进程，不刷新 UI
        private void ResumeAllProcessesSync()
        {
            List<ProcItem> snap;
            lock (stateLock) { snap = suspendedProcs.Values.ToList(); suspendedProcs.Clear(); }
            foreach (ProcItem item in snap)
            {
                IntPtr hProc = IntPtr.Zero;
                try
                {
                    hProc = OpenProcess(PROCESS_SUSPEND_RESUME, false, item.Pid);
                    if (hProc != IntPtr.Zero) NtResumeProcess(hProc);
                }
                catch { }
                finally { if (hProc != IntPtr.Zero) CloseHandle(hProc); }
            }
        }

        private class SampleResult { public List<ProcItem> SuspendedList; public List<ProcItem> ActiveList; }

        private async Task RefreshProcessListAsync()
        {
            if (isUpdating || isHotkeyProcessing || !Visible || WindowState == FormWindowState.Minimized) return;
            isUpdating = true;
            try
            {
                var sample = await Task.Run(() => SampleProcessesInternal(false));
                currentDisplayList = BuildDisplayList(sample.SuspendedList, sample.ActiveList);
                UpdateButtonsUI(currentDisplayList);
            }
            catch { }
            finally { isUpdating = false; }
        }

        private List<ProcItem> BuildDisplayList(List<ProcItem> suspendedList, List<ProcItem> activeList)
        {
            var result = suspendedList.OrderBy(x => x.SuspendedAt).Take(MaxDisplayRows).ToList();
            int slotsLeft = MaxDisplayRows - result.Count;
            if (slotsLeft > 0)
            {
                var topActive = activeList
                    .OrderByDescending(x => currentSortColumn == SortColumn.Cpu ? x.Cpu : x.Gpu)
                    .ThenByDescending(x => currentSortColumn == SortColumn.Cpu ? x.Gpu : x.Cpu)
                    .Take(slotsLeft);
                result.AddRange(SortActiveEnumerable(topActive));
            }
            return result;
        }

        private SampleResult SampleProcessesInternal(bool forceFreshCpuBaseline)
        {
            sampleLock.Wait();
            try
            {
                int coreCount = Environment.ProcessorCount;
                double elapsedMs = (DateTime.UtcNow - lastSampleTime).TotalMilliseconds;
                bool hasValidPrev = !forceFreshCpuBaseline && lastSampleTime != DateTime.MinValue && elapsedMs > 150 && elapsedMs < 15000;

                Process[] allProcs = Process.GetProcesses();
                try
                {
                    Dictionary<int, TimeSpan> baselineCpu = null;
                    DateTime baselineTime = DateTime.MinValue;
                    if (!hasValidPrev)
                    {
                        baselineCpu = new Dictionary<int, TimeSpan>();
                        baselineTime = DateTime.UtcNow;
                        foreach (Process p in allProcs)
                        {
                            try { if (p.Id > 4 && p.Id != selfPid && !whitelist.Contains(p.ProcessName)) baselineCpu[p.Id] = p.TotalProcessorTime; }
                            catch { }
                        }
                    }

                    Dictionary<int, double> gpuMap = GetGpuUsagePerProcess(180);
                    DateTime sampleEnd = DateTime.UtcNow;
                    var refCpu = hasValidPrev ? lastCpuTimes : baselineCpu;
                    DateTime refTime = hasValidPrev ? lastSampleTime : baselineTime;
                    double totalElapsedMs = (sampleEnd - refTime).TotalMilliseconds;
                    bool canCalcCpu = totalElapsedMs > 50;

                    var curCpu = new Dictionary<int, TimeSpan>();
                    var alive = new HashSet<int>();
                    var activeList = new List<ProcItem>();
                    Dictionary<int, ProcItem> suspSnap;
                    lock (stateLock) { suspSnap = new Dictionary<int, ProcItem>(suspendedProcs); }

                    foreach (Process p in allProcs)
                    {
                        try
                        {
                            int pid = p.Id;
                            alive.Add(pid);
                            if (pid <= 4 || pid == selfPid || whitelist.Contains(p.ProcessName) || suspSnap.ContainsKey(pid)) continue;

                            TimeSpan ct = p.TotalProcessorTime;
                            curCpu[pid] = ct;
                            double cpuPct = 0;
                            if (canCalcCpu && refCpu != null && refCpu.ContainsKey(pid))
                            {
                                cpuPct = ((ct - refCpu[pid]).TotalMilliseconds / (totalElapsedMs * coreCount)) * 100.0;
                                if (cpuPct < 0) cpuPct = 0; else if (cpuPct > 100) cpuPct = 100;
                            }

                            double gpuPct = gpuMap.ContainsKey(pid) ? Math.Min(100, gpuMap[pid]) : 0;
                            string title = ""; IntPtr hWnd = IntPtr.Zero;
                            try { title = p.MainWindowTitle; } catch { }
                            try { hWnd = p.MainWindowHandle; } catch { }

                            activeList.Add(new ProcItem
                            {
                                Pid = pid, Name = p.ProcessName, Title = title,
                                Cpu = Math.Round(cpuPct, 1), Gpu = Math.Round(gpuPct, 1),
                                IsSuspended = false, SavedWindowHandle = hWnd
                            });
                        }
                        catch { }
                    }

                    lastCpuTimes = curCpu;
                    lastSampleTime = sampleEnd;

                    var liveSusp = new List<ProcItem>();
                    lock (stateLock)
                    {
                        foreach (int pid in suspendedProcs.Keys.ToList())
                        {
                            if (!alive.Contains(pid)) suspendedProcs.Remove(pid);
                            else liveSusp.Add(suspendedProcs[pid]);
                        }
                    }
                    return new SampleResult { SuspendedList = liveSusp, ActiveList = activeList };
                }
                finally { foreach (Process p in allProcs) { try { p.Dispose(); } catch { } } }
            }
            finally { sampleLock.Release(); }
        }

        private Dictionary<int, double> GetGpuUsagePerProcess(int sleepMs)
        {
            var result = new Dictionary<int, double>();
            var counters = new List<Tuple<int, PerformanceCounter>>();
            try
            {
                PerformanceCounterCategory cat = new PerformanceCounterCategory("GPU Engine");
                foreach (string name in cat.GetInstanceNames())
                {
                    if (!name.StartsWith("pid_")) continue;
                    if (name.Contains("engtype_3D") || name.Contains("engtype_Compute"))
                    {
                        int u2 = name.IndexOf('_', 4), pid;
                        if (u2 > 4 && int.TryParse(name.Substring(4, u2 - 4), out pid) && pid > 4 && pid != selfPid)
                            counters.Add(Tuple.Create(pid, new PerformanceCounter("GPU Engine", "Utilization Percentage", name, true)));
                    }
                }
                foreach (var c in counters) { try { c.Item2.NextValue(); } catch { } }
                Thread.Sleep(sleepMs);
                foreach (var c in counters)
                {
                    try
                    {
                        float val = c.Item2.NextValue();
                        if (val > 0) result[c.Item1] = (result.ContainsKey(c.Item1) ? result[c.Item1] : 0) + val;
                    }
                    catch { }
                }
            }
            catch { Thread.Sleep(sleepMs); }
            finally { foreach (var c in counters) { try { c.Item2.Dispose(); } catch { } } }
            return result;
        }

        private void UpdateButtonsUI(List<ProcItem> items)
        {
            if (InvokeRequired) { BeginInvoke(new Action(() => UpdateButtonsUI(items))); return; }
            for (int i = 0; i < MaxDisplayRows; i++)
            {
                ProcessRowButton btn = procButtons[i];
                btn.RowIndex = i;
                btn.Item = (items != null && i < items.Count) ? items[i] : null;
                btn.Enabled = btn.Item != null;
                btn.Invalidate();
            }
        }

        [STAThread]
        static void Main(string[] args)
        {
            bool minStart = args != null && args.Any(a => a.Equals("--minimized", StringComparison.OrdinalIgnoreCase));
            // 先提权再抢占单实例互斥锁，避免 UIPI 拦截唤起消息和父子锁冲突
            if (!IsRunAsAdmin())
            {
                try
                {
                    Process.Start(new ProcessStartInfo
                    {
                        UseShellExecute = true, WorkingDirectory = Environment.CurrentDirectory,
                        FileName = Application.ExecutablePath, Arguments = minStart ? "--minimized" : "", Verb = "runas"
                    });
                    return;
                }
                catch { }
            }

            bool createdNew;
            using (Mutex mutex = new Mutex(true, "ROG_ProcessFreezer_SingleInstance_Mutex", out createdNew))
            {
                if (!createdNew) { PostMessage((IntPtr)0xffff, WM_SHOW_SELF, IntPtr.Zero, IntPtr.Zero); return; }
                Application.EnableVisualStyles();
                Application.SetCompatibleTextRenderingDefault(false);
                Application.Run(new MainForm(minStart));
            }
        }

        private static bool IsRunAsAdmin()
        {
            try { return new WindowsPrincipal(WindowsIdentity.GetCurrent()).IsInRole(WindowsBuiltInRole.Administrator); }
            catch { return false; }
        }
    }
}
