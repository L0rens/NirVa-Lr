import QtQuick
import QtQuick.Controls

Rectangle {
    id: root
    width: 1920
    height: 1080
    color: light ? "#e5d8c7" : "#231b2a"
    property bool busy: false
    property bool failed: false
    property date now: new Date()
    readonly property bool light: config.Palette === "Sumi"
    readonly property color ink: light ? "#42332f" : "#fff3f6"
    readonly property color accent: light ? "#9d4736" : "#f2bcda"
    readonly property color field: light ? "#e9dbcc" : "#49394d"
    function submit() {
        if (busy || !account.text.trim() || sessions.currentIndex < 0) return
        busy = true
        failed = false
        sddm.login(account.text.trim(), password.text, sessions.currentIndex)
        password.clear()
    }
    Connections {
        target: sddm
        function onLoginFailed() {
            root.busy = false
            root.failed = true
            password.forceActiveFocus()
        }
    }
    Timer { interval: 1000; repeat: true; running: true; onTriggered: root.now = new Date() }
    Image {
        anchors.fill: parent
        source: config.Background || ""
        fillMode: Image.PreserveAspectCrop
    }
    Rectangle {
        width: 396
        height: 494
        radius: 28
        scale: Math.min(1.35, root.height / 850, root.width / 550)
        anchors.centerIn: parent
        anchors.horizontalCenterOffset: root.width > root.height * 1.35 ? root.width * 0.225 : 0
        color: root.light ? "#f5fff5e7" : "#f2261e2d"
        border.color: "#40ffffff"
        Column {
            anchors.centerIn: parent
            width: 310
            spacing: 12
            Text {
                anchors.horizontalCenter: parent.horizontalCenter
                text: Qt.formatTime(root.now,"HH:mm")
                font.pixelSize: 64
                color: root.ink
            }
            Text {
                anchors.horizontalCenter: parent.horizontalCenter
                text: Qt.locale("ru_RU").toString(root.now,"dddd, d MMMM")
                font.pixelSize: 16
                color: root.accent
            }
            Item { width: 1; height: 10 }
            component Entry: TextField {
                width: 310
                height: 48
                leftPadding: 18
                color: root.ink
                font.pixelSize: 16
                placeholderTextColor: root.ink
                background: Rectangle {
                    color: root.field
                    radius: 16
                    border.color: parent.activeFocus ? root.accent : "transparent"
                }
            }
            Entry {
                id: account
                placeholderText: "Пользователь"
                text: userModel.lastUser
                onAccepted: password.forceActiveFocus()
            }
            Entry {
                id: password
                echoMode: TextInput.Password
                placeholderText: "Пароль"
                onAccepted: root.submit()
            }
            Button {
                width: 310; height: 48
                enabled: !root.busy
                background: Rectangle { radius: 16; color: root.accent; opacity: parent.down ? 0.75 : 1 }
                contentItem: Text {
                    text: root.busy ? "Вход…" : "Войти"
                    color: root.light ? "white" : "#261e2d"
                    font.pixelSize: 16
                    font.bold: true
                    horizontalAlignment: Text.AlignHCenter
                    verticalAlignment: Text.AlignVCenter
                }
                onClicked: root.submit()
            }
            ComboBox {
                id: sessions
                width: 310; height: 38
                model: sessionModel
                textRole: "name"
                currentIndex: Math.max(0, sessionModel.lastIndex)
                background: Rectangle { radius: 12; color: root.field }
                palette.buttonText: root.ink
            }
            Text {
                anchors.horizontalCenter: parent.horizontalCenter
                color: root.accent
                text: root.failed ? "Не удалось войти. Проверь раскладку." : ""
                font.pixelSize: 14
                height: 18
            }
        }
        Component.onCompleted: (account.text ? password : account).forceActiveFocus()
    }
}
