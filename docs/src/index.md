# Native UI for Rust

Write your view and actions in Rust. Render them with WinUI 3 on Windows,
GTK4/libadwaita on Linux, or SwiftUI on macOS.

## One Rust component, three native renderers

The Reading Settings example shows the same form and initial values on each
desktop. Each screenshot is cropped to the **Reading pane**. Select an image
to see it at its original size.

<div class="renderer-gallery">
    <figure>
        <figcaption>Windows · WinUI 3</figcaption>
        <a href="images/reading-pane-windows.png">
            <img src="images/reading-pane-windows.png" alt="WinUI Reading pane with a text box, an off toggle switch, and Comfortable selected in the page density picker.">
        </a>
    </figure>
    <figure>
        <figcaption>Linux · GTK4 and libadwaita</figcaption>
        <a href="images/reading-pane-linux.png">
            <img src="images/reading-pane-linux.png" alt="GTK Reading pane with a profile name entry, an off switch, and Comfortable selected in the page density dropdown.">
        </a>
    </figure>
    <figure>
        <figcaption>macOS · SwiftUI</figcaption>
        <a href="images/reading-pane-macos.png">
            <img src="images/reading-pane-macos.png" alt="SwiftUI Reading pane with Reader selected in the profile name field, an off switch, and Comfortable selected in the page density picker.">
        </a>
    </figure>
</div>

### The shared Rust component

All three hosts call this method from the Reading tab. It defines the field
labels, values, and typed actions. Each renderer supplies its own native
text field, switch, and picker.

```rust,ignore
{{#include ../../examples/settings/src/lib.rs:reading-pane}}
```

[Run the example](getting-started.md) ·
[Browse the components](components.md) ·
[View the Rust source](https://github.com/deploydash/native-ui/blob/main/examples/settings/src/lib.rs)
