#!/usr/bin/env python3
"""Exercise the native form controls of the release example through AT-SPI."""

import subprocess
import sys
import time
from pathlib import Path

import gi

gi.require_version("Atspi", "2.0")
from gi.repository import Atspi, GLib


def children(node):
    for index in range(node.get_child_count()):
        child = node.get_child_at_index(index)
        if child is not None:
            yield child


def descendants(node):
    for child in children(node):
        yield child
        yield from descendants(child)


def wait_for(find, label):
    deadline = time.monotonic() + 10
    while time.monotonic() < deadline:
        try:
            result = find()
            if result is not None:
                return result
        except GLib.Error:
            pass
        time.sleep(0.1)
    raise AssertionError(f"Could not find {label}")


def by_id(app, identifier, name):
    def find():
        matches = [
            element for element in descendants(app)
            if element.get_accessible_id() == identifier
            and element.get_state_set().contains(Atspi.StateType.SHOWING)
        ]
        assert len(matches) <= 1, f"Duplicate accessible ID {identifier}"
        if matches and matches[0].get_name() == name:
            return matches[0]

    return wait_for(find, f"{identifier} with name {name!r}")


def invoke(control, name):
    actions = [control.get_action_name(i) for i in range(control.get_n_actions())]
    assert name in actions, actions
    assert control.do_action(actions.index(name))


def child_with_role(root, role):
    return next((node for node in descendants(root)
                 if node.get_role() == role
                 and node.get_state_set().contains(Atspi.StateType.SHOWING)), None)


def progress_is(app, expected):
    def check():
        indicator = by_id(app, "Settings.SavedFields", "Saved fields")
        assert indicator.get_role() == Atspi.Role.PROGRESS_BAR
        minimum = Atspi.Value.get_minimum_value(indicator)
        maximum = Atspi.Value.get_maximum_value(indicator)
        value = Atspi.Value.get_current_value(indicator)
        return indicator if abs((value - minimum) / (maximum - minimum) - expected) < 0.005 else None

    wait_for(check, f"progress at {expected:.0%}")


def exercise_form(app):
    save = by_id(app, "Settings.Save", "Save settings")
    assert save.get_role() == Atspi.Role.PUSH_BUTTON
    assert not save.get_state_set().contains(Atspi.StateType.SENSITIVE)
    progress_is(app, 1.0)

    name = by_id(app, "Settings.ProfileName", "Profile name")
    assert "EditableText" in name.get_interfaces()
    assert Atspi.Text.get_text(name, 0, -1) == "Reader"
    assert Atspi.EditableText.set_text_contents(name, "River Reader")
    progress_is(app, 0.87)

    toggle = by_id(app, "Settings.LineWrapping", "Line wrapping")
    assert toggle.get_role() == Atspi.Role.SWITCH
    assert not toggle.get_state_set().contains(Atspi.StateType.CHECKED)
    invoke(toggle, "toggle")
    wait_for(lambda: toggle if toggle.get_state_set().contains(Atspi.StateType.CHECKED) else None,
             "line wrapping switched on")
    progress_is(app, 0.75)

    picker = by_id(app, "Settings.PageDensity", "Page density")
    assert picker.get_role() == Atspi.Role.COMBO_BOX
    trigger = wait_for(lambda: child_with_role(picker, Atspi.Role.TOGGLE_BUTTON), "picker trigger")
    invoke(trigger, "click")
    popup = wait_for(lambda: child_with_role(picker, Atspi.Role.LIST_BOX), "picker menu")
    choices = wait_for(lambda: next(
        (node for node in descendants(popup) if "Selection" in node.get_interfaces()), None
    ), "picker choices")
    assert Atspi.Selection.select_child(choices, 1)
    invoke(popup, "default.activate")
    progress_is(app, 0.62)

    save = by_id(app, "Settings.Save", "Save settings")
    assert save.get_state_set().contains(Atspi.StateType.SENSITIVE)
    invoke(save, "click")
    by_id(app, "Settings.SavedProfile", "River Reader · Compact · Line wrapping on")
    assert not by_id(app, "Settings.Save", "Save settings").get_state_set().contains(Atspi.StateType.SENSITIVE)
    progress_is(app, 1.0)
    print("AT-SPI edited the text field, switched line wrapping on, selected Compact, and saved the resulting profile.")


def focus_by_keyboard(control):
    for _ in range(25):
        if control.get_state_set().contains(Atspi.StateType.FOCUSED):
            return
        subprocess.run(["xdotool", "key", "Tab"], check=True)
        time.sleep(0.06)
    raise AssertionError(f"Keyboard focus did not reach {control.get_name()}")


def exercise_advanced(app):
    windows = subprocess.check_output(["xdotool", "search", "--onlyvisible", "--name",
                                       "^Reading Settings$"], text=True).splitlines()
    assert len(windows) == 1
    subprocess.run(["xdotool", "windowfocus", "--sync", windows[0]], check=True)
    tabs = by_id(app, "Settings.Pages", "Settings sections")
    tab = by_id(app, "Settings.Tab.Advanced", "Advanced").get_parent()
    tab_list = tab.get_parent()
    assert tab.get_role() == Atspi.Role.PAGE_TAB
    assert tab_list.get_role() == Atspi.Role.PAGE_TAB_LIST
    assert Atspi.Selection.select_child(tab_list, tab.get_index_in_parent())
    assert child_with_role(tabs, Atspi.Role.SCROLL_PANE) is not None

    check = by_id(app, "Settings.HighlightLine", "Highlight the current line")
    assert check.get_role() == Atspi.Role.CHECK_BOX
    assert not check.get_state_set().contains(Atspi.StateType.CHECKED)
    focus_by_keyboard(check)
    subprocess.run(["xdotool", "key", "space"], check=True)
    wait_for(lambda: check if check.get_state_set().contains(Atspi.StateType.CHECKED) else None,
             "checked highlight option")

    slider = by_id(app, "Settings.FontSize", "Text size")
    assert slider.get_role() == Atspi.Role.SLIDER
    assert Atspi.Value.set_current_value(slider, 22.5)
    assert Atspi.Value.get_current_value(slider) == 22
    stepper = by_id(app, "Settings.ParagraphSpacing", "Paragraph spacing")
    assert stepper.get_role() == Atspi.Role.SPIN_BUTTON
    assert Atspi.Value.set_current_value(stepper, 10)

    radio_group = by_id(app, "Settings.Alignment", "Text alignment")
    choices = {button.get_name(): button for button in children(radio_group)
               if button.get_role() == Atspi.Role.RADIO_BUTTON}
    focus_by_keyboard(choices["Left"])
    subprocess.run(["xdotool", "key", "Down"], check=True)
    centered = choices["Centered"]
    wait_for(lambda: centered if centered.get_state_set().contains(Atspi.StateType.CHECKED) else None,
             "selected Centered option")

    details = by_id(app, "Settings.Details", "Preview details")
    assert not details.get_state_set().contains(Atspi.StateType.EXPANDED)
    invoke(details, "activate")
    notes = by_id(app, "Settings.Notes", "Reading notes")
    assert Atspi.EditableText.set_text_contents(notes, "Line one\nLine two")
    password = by_id(app, "Settings.SamplePassphrase", "Sample passphrase")
    assert password.get_role() == Atspi.Role.PASSWORD_TEXT
    assert Atspi.EditableText.set_text_contents(password, "sample only")
    by_id(app, "Settings.PassphraseStatus", "Sample passphrase entered")

    invoke(by_id(app, "Settings.Save", "Save settings"), "click")
    by_id(app, "Settings.AdvancedSaved", "22 pt · 10 px · Centered · Highlight on · 2 note lines")
    progress_is(app, 1.0)
    invoke(details, "activate")
    wait_for(lambda: details if not details.get_state_set().contains(Atspi.StateType.EXPANDED) else None,
             "collapsed Preview details")
    print("AT-SPI and keyboard changed the native advanced controls and saved the expected settings.")


def exercise_profiles(app):
    tab = by_id(app, "Settings.Tab.Profiles", "Profiles").get_parent()
    assert Atspi.Selection.select_child(tab.get_parent(), tab.get_index_in_parent())
    by_id(app, "Settings.ProfileMatches", "3 matching profiles")
    search = by_id(app, "Settings.ProfileSearch", "Search profiles")
    assert "EditableText" in search.get_interfaces()
    assert Atspi.EditableText.set_text_contents(search, "  research  ")
    by_id(app, "Settings.ProfileMatches", "1 matching profile")

    options = by_id(app, "Settings.ProfileList", "Reading profiles")
    research = by_id(app, "Settings.Profile.Research", "Research Notes")
    assert [row.get_name() for row in children(options)
            if row.get_state_set().contains(Atspi.StateType.SHOWING)] == ["Research Notes"]
    assert Atspi.Selection.select_child(options, research.get_index_in_parent())
    by_id(app, "Settings.ProfileSelection", "Selected profile: Research Notes")
    assert Atspi.EditableText.set_text_contents(search, "not a profile")
    by_id(app, "Settings.ProfileMatches", "No matching profiles")
    assert Atspi.EditableText.set_text_contents(search, "")
    by_id(app, "Settings.ProfileMatches", "3 matching profiles")
    by_id(app, "Settings.ProfileSelection", "Selected profile: Research Notes")
    research = by_id(app, "Settings.Profile.Research", "Research Notes")
    assert research.get_state_set().contains(Atspi.StateType.SELECTED)

    actions = by_id(app, "Settings.ProfileActions", "Profile actions")
    activate = child_with_role(actions, Atspi.Role.TOGGLE_BUTTON)
    invoke(activate, "click")
    menu_items = wait_for(lambda: [
        item for item in descendants(app)
        if item.get_role() == Atspi.Role.MENU_ITEM
        and item.get_state_set().contains(Atspi.StateType.SHOWING)
    ] or None, "native profile menu")
    menu_items = {item.get_name(): item for item in menu_items}
    assert not menu_items["Import profile"].get_state_set().contains(Atspi.StateType.SENSITIVE)
    invoke(menu_items["Show profile help"], "click")
    by_id(app, "Settings.ProfileHelp", "Choose a profile to preview its reading preferences.")
    print("AT-SPI filtered the native list, selected Research Notes, and invoked the native profile menu.")


def main():
    if len(sys.argv) != 2:
        raise SystemExit("Usage: gtk.py path/to/settings")
    binary = Path(sys.argv[1]).resolve(strict=True)
    with subprocess.Popen([str(binary)]) as process:
        try:
            app = wait_for(
                lambda: next((node for node in children(Atspi.get_desktop(0))
                              if node.get_process_id() == process.pid), None),
                "the settings process on AT-SPI",
            )
            exercise_form(app)
            exercise_advanced(app)
            exercise_profiles(app)
        finally:
            if process.poll() is None:
                process.terminate()
                try:
                    process.wait(timeout=5)
                except subprocess.TimeoutExpired:
                    process.kill()


if __name__ == "__main__":
    main()
