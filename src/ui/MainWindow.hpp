// SPDX-License-Identifier: AGPL-3.0-only
#pragma once

#include "core/ConfigStorage.hpp"
#include "core/DeviceModel.hpp"
#include "core/HidTransport.hpp"

#include <QMainWindow>
#include <memory>
#include <optional>

class QAction;
class QCloseEvent;
class QComboBox;
class QLabel;
class QMenu;
class QPushButton;
class QTabWidget;
class QThread;
class QTimer;

namespace ms963wb {

class ButtonsTab;
class LedTab;
class ServicesTab;
class MacroTab;
class PerformanceTab;

class MainWindow : public QMainWindow {
    Q_OBJECT

public:
    explicit MainWindow(const QString& configDir = ConfigStorage::defaultConfigDir(),
                        std::unique_ptr<HidTransport> transport = nullptr,
                        QWidget* parent = nullptr);
    ~MainWindow() override;

    DeviceModel& model() { return model_; }
    ButtonsTab* buttonsTab() const { return buttonsTab_; }
    ServicesTab* servicesTab() const { return servicesTab_; }
    MacroTab* macroTab() const { return macroTab_; }
    PerformanceTab* performanceTab() const { return performanceTab_; }
    LedTab* ledTab() const { return ledTab_; }
    bool isBusy() const { return workerBusy_; }
    QString deviceStatusText() const;

    void refreshDeviceStatus();
    void applyCurrentProfile();
    void syncFromDevice();
    void pollDeviceStatusOnce();

    // Programmatic import/export helpers (also tested in unit tests)
    bool importProfileFromFile(const QString& filePath, QString* errorOut = nullptr);
    bool exportProfileToFile(const QString& filePath, QString* errorOut = nullptr);
    static QString aboutText();

signals:
    void applyFinished(bool hardwareWritten, const QString& message);
    void syncFinished(bool ok, const QString& message);

protected:
    void closeEvent(QCloseEvent* event) override;

private:
    void setupMenus();
    void promptSelfInstall();
    void onInstallClicked();
    void onUninstallClicked();
    void setControlsBusy(bool busy);
    void applyProfileNow(bool includeKeyMap);
    void syncFromDeviceInternal(bool silent);
    void onProfileChanged(int index);
    void onResetProfileClicked();
    void onImportProfileClicked();
    void onExportProfileClicked();
    void onAboutClicked();
    void onCopyUdevCommandClicked();

    QString configDir_;
    DeviceModel model_;
    std::unique_ptr<HidTransport> transport_;
    bool deviceDetected_ = false;
    bool deviceAccessible_ = false;
    bool workerBusy_ = false;
    bool pendingQuickApply_ = false;
    qint64 lastDpiRepairMs_ = 0;
    bool keyMapDirty_ = true;  // açılışta ilk Uygula tuş haritasını da yazar (cihazdaki eski atamalar temizlenir)
    QThread* activeWorker_ = nullptr;
    std::optional<DeviceStatus> lastDeviceStatus_;
    QTimer* pollTimer_ = nullptr;

    QComboBox* profileCombo_ = nullptr;
    QPushButton* syncBtn_ = nullptr;
    QPushButton* resetBtn_ = nullptr;
    QPushButton* applyBtn_ = nullptr;

    QTabWidget* tabs_ = nullptr;
    ButtonsTab* buttonsTab_ = nullptr;
    ServicesTab* servicesTab_ = nullptr;
    MacroTab* macroTab_ = nullptr;
    PerformanceTab* performanceTab_ = nullptr;
    LedTab* ledTab_ = nullptr;

    QLabel* statusDeviceLabel_ = nullptr;
    QPushButton* copyUdevBtn_ = nullptr;
    QPushButton* refreshDevBtn_ = nullptr;

};

}  // namespace ms963wb
