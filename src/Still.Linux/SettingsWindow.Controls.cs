using Avalonia.Automation;
using Avalonia.Controls.Primitives;
using Avalonia.Input;
using Avalonia.Layout;

namespace Still.Linux;

/// <summary>Row builders shared by the settings pages: label on the left, control on the right.</summary>
public sealed partial class SettingsWindow
{
    private const string RowColumns = "*,260";
    private static readonly FontFamily Mono = LinuxDesktop.MonoFamily;

    private static TextBlock Copy(string text) => new() { Text = text, FontSize = 13, Foreground = Ui.Muted, TextWrapping = TextWrapping.Wrap, LineHeight = 19 };

    private void Section(string title, string? subtitle = null)
    {
        panel.Children.Add(new TextBlock { Text = title, FontSize = 16, FontWeight = FontWeight.SemiBold, Margin = new Thickness(0, panel.Children.Count == 0 ? 0 : 30, 0, 8) });
        if (subtitle != null) Note(subtitle);
    }

    private TextBlock Note(string text) { var t = Copy(text); t.Margin = new Thickness(0, 0, 0, 8); panel.Children.Add(t); return t; }

    private void Row(string name, Control content, Control target)
    {
        var row = new Grid { ColumnDefinitions = new ColumnDefinitions(RowColumns), Margin = new Thickness(0, 5), MinHeight = 34 };
        row.Children.Add(new Label { Content = name, Target = target, Padding = new Thickness(0), VerticalAlignment = VerticalAlignment.Center });
        AutomationProperties.SetName(target, name.Replace("_", ""));
        Grid.SetColumn(content, 1); row.Children.Add(content);
        panel.Children.Add(row);
    }

    private ComboBox Choice(string name, IEnumerable<string> values, string selected, Action<string> change)
    {
        var combo = new ComboBox { ItemsSource = values.ToArray(), SelectedItem = selected };
        combo.SelectionChanged += (_, _) => { if (syncing || combo.SelectedItem is not string value || value == selected) return; selected = value; change(value); app.Apply(); };
        Row(name, combo, combo); return combo;
    }

    private ToggleSwitch Check(string name, bool value, Action<bool> change, bool rebuild = false)
    {
        var row = new Grid { ColumnDefinitions = new ColumnDefinitions("*,Auto"), Margin = new Thickness(0, 5), MinHeight = 34, Background = Brushes.Transparent };
        var label = new TextBlock { Text = name, VerticalAlignment = VerticalAlignment.Center, TextWrapping = TextWrapping.Wrap, Margin = new Thickness(0, 0, 12, 0) };
        var toggle = new ToggleSwitch { IsChecked = value, OnContent = null, OffContent = null, MinWidth = 0, VerticalAlignment = VerticalAlignment.Center };
        AutomationProperties.SetName(toggle, name);
        Grid.SetColumn(toggle, 1);
        row.Children.Add(label); row.Children.Add(toggle);
        label.PointerPressed += (_, _) => { if (toggle.IsEnabled) toggle.IsChecked = !(toggle.IsChecked ?? false); };
        toggle.PropertyChanged += (_, e) => { if (e.Property == IsEnabledProperty) label.Opacity = toggle.IsEnabled ? 1 : .45; };
        toggle.IsCheckedChanged += (_, _) => { if (syncing) return; change(toggle.IsChecked == true); app.Apply(); if (rebuild) RebuildPage(); };
        panel.Children.Add(row); return toggle;
    }

    private Slider Range(string name, double min, double max, double value, double step, Action<double> change, string format = "0")
    {
        var slider = new Slider { Minimum = min, Maximum = max, Value = value, TickFrequency = step, IsSnapToTickEnabled = true, SmallChange = step, LargeChange = step * 5, VerticalAlignment = VerticalAlignment.Center };
        var number = new TextBlock { Text = value.ToString(format), Width = 52, TextAlignment = TextAlignment.Right, Foreground = Ui.Muted, VerticalAlignment = VerticalAlignment.Center };
        var row = new DockPanel();
        DockPanel.SetDock(number, Dock.Right); row.Children.Add(number); row.Children.Add(slider);
        Row(name, row, slider);
        slider.ValueChanged += (_, _) => { number.Text = slider.Value.ToString(format); if (syncing) return; change(slider.Value); app.Apply(); };
        return slider;
    }

    private void ColorChoice(string name, string selected, Action<string> change)
    {
        var picker = new ColorPicker { Color = Color.Parse(selected), IsAlphaEnabled = false, IsAlphaVisible = false, Margin = new Thickness(0, 0, 8, 0) };
        // Type or paste a hex code (#FF2BD6, FF2BD6 or #F2D); a valid code applies as you type.
        var hex = new TextBox { Text = selected.ToUpperInvariant(), MaxLength = 9, Watermark = "#RRGGBB", VerticalContentAlignment = VerticalAlignment.Center };
        ToolTip.SetTip(hex, "Type a hex colour such as #E8A92C or #FFF");
        var row = new DockPanel();
        DockPanel.SetDock(picker, Dock.Left); row.Children.Add(picker); row.Children.Add(hex);
        Row(name, row, hex);
        AutomationProperties.SetName(picker, "Pick " + name.Replace("_", "").ToLowerInvariant());
        AutomationProperties.SetName(hex, name.Replace("_", "") + " hex code");
        bool updating = false;
        void Set(string value, bool fromText)
        {
            if (value.Equals(selected, StringComparison.OrdinalIgnoreCase)) return;
            selected = value;
            updating = true;
            if (fromText) picker.Color = Color.Parse(value); else hex.Text = value;
            updating = false;
            change(value); app.Apply();
        }
        picker.ColorChanged += (_, e) =>
        {
            if (updating) return;
            var c = e.NewColor;
            Set($"#{c.R:X2}{c.G:X2}{c.B:X2}", false);
        };
        hex.TextChanged += (_, _) =>
        {
            if (updating) return;
            string? value = Preferences.ParseHexColor(hex.Text);
            if (value == null && !string.IsNullOrWhiteSpace(hex.Text)) hex.BorderBrush = Ui.Warning; else hex.ClearValue(TextBox.BorderBrushProperty);
            if (value != null) Set(value, true);
        };
        // Leaving the box (or pressing Enter) tidies it to the colour in use, e.g. "f2d" becomes "#FF22DD".
        void Tidy() { updating = true; hex.Text = selected; hex.ClearValue(TextBox.BorderBrushProperty); updating = false; }
        hex.LostFocus += (_, _) => Tidy();
        hex.KeyDown += (_, e) => { if (e.Key == Key.Enter) { Tidy(); e.Handled = true; } };
    }

    /// <summary>A clock drawn on the flat stage with its name underneath. The selected card has an accent outline.</summary>
    private static Button FaceCard(Preferences look, DateTime time, string title, string automationName, bool active, double height, Action choose)
    {
        var face = new ClockFace(); face.Update(look, time);
        var content = new StackPanel();
        content.Children.Add(new Border
        {
            Height = height, CornerRadius = new CornerRadius(6), Background = Ui.Stage,
            BorderBrush = active ? Ui.Accent : Brushes.Transparent, BorderThickness = new Thickness(2),
            Child = new Viewbox { Child = face, Stretch = Stretch.Uniform, StretchDirection = StretchDirection.DownOnly, Margin = new Thickness(10) }
        });
        content.Children.Add(new TextBlock { Text = title, FontSize = 13, FontWeight = active ? FontWeight.SemiBold : FontWeight.Normal, Margin = new Thickness(2, 6, 0, 2) });
        var button = new Button
        {
            Content = content, Padding = new Thickness(6), Margin = new Thickness(0, 0, 4, 6), Background = Brushes.Transparent, BorderThickness = new Thickness(0),
            HorizontalAlignment = HorizontalAlignment.Stretch, HorizontalContentAlignment = HorizontalAlignment.Stretch
        };
        AutomationProperties.SetName(button, automationName + (active ? ", selected" : ""));
        button.Click += (_, _) => choose();
        return button;
    }

    private static UniformGrid Gallery(int columns) => new() { Columns = columns, Margin = new Thickness(-6, 0, -10, 0) };
}
