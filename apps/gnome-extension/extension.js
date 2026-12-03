import Gio from 'gi://Gio';
import St from 'gi://St';
import {Extension} from 'resource:///org/gnome/shell/extensions/extension.js';
import * as Main from 'resource:///org/gnome/shell/ui/main.js';

const DBUS_IFACE = `
<node>
  <interface name="dev.ollo.GnomeBridge">
    <method name="SetGeometry">
      <arg type="i" direction="in" name="x"/>
      <arg type="i" direction="in" name="y"/>
      <arg type="i" direction="in" name="width"/>
      <arg type="i" direction="in" name="height"/>
      <arg type="b" direction="in" name="visible"/>
    </method>
    <method name="Ping">
      <arg type="s" direction="out" name="version"/>
    </method>
  </interface>
</node>`;

export default class OlloBridgeExtension extends Extension {
    enable() {
        this._overlay = new St.Widget({
            reactive: false,
            visible: false,
            style_class: 'ollo-bridge-slot',
        });
        Main.layoutManager.addChrome(this._overlay, {
            affectsInputRegion: false,
            trackFullscreen: true,
        });

        this._dbus = Gio.DBusExportedObject.wrapJSObject(DBUS_IFACE, this);
        this._dbus.export(Gio.DBus.session, '/dev/ollo/GnomeBridge');
    }

    disable() {
        if (this._dbus) {
            this._dbus.unexport();
            this._dbus = null;
        }
        if (this._overlay) {
            Main.layoutManager.removeChrome(this._overlay);
            this._overlay.destroy();
            this._overlay = null;
        }
    }

    SetGeometry(x, y, width, height, visible) {
        if (!this._overlay) {
            return;
        }
        this._overlay.set_position(x, y);
        this._overlay.set_size(Math.max(1, width), Math.max(1, height));
        this._overlay.visible = Boolean(visible);
    }

    Ping() {
        return 'ollo-gnome-bridge-0.1.0';
    }
}
