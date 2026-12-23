cask "still" do
  arch arm: "arm64", intel: "x64"

  version "4.0.0"
  sha256 arm:   "4aa6ed1f83b1880203f065cb0f0426ae643db5e0e9ad0882961813b29de4e783",
         intel: "8dc3ef07f42be67d5fd242ac5bbe6fad59b4893e685d7fb8b4b4f3bd72107669"

  url "https://github.com/danny19862025/still-clock/releases/download/v#{version}/Still-macos-#{arch}.dmg"
  name "Still"
  desc "Desktop clock with presets, calendar and weather"
  homepage "https://danny19862025.github.io/still-clock/"

  livecheck do
    url :url
    strategy :github_latest
  end

  depends_on macos: :monterey

  app "Still.app"

  uninstall quit: "io.github.danny19862025.still"

  # The login item is only removed here, so that upgrades keep the user's choice.
  zap launchctl: "io.github.danny19862025.still",
      trash:     [
        "~/Library/Application Support/still",
        "~/Library/LaunchAgents/io.github.danny19862025.still.plist",
      ]

  caveats <<~EOS
    Still is not signed with an Apple developer certificate, so macOS blocks it
    until you remove the quarantine flag:
      xattr -dr com.apple.quarantine #{appdir}/Still.app
  EOS
end
