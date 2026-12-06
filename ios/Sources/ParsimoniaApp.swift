// SPDX-License-Identifier: Apache-2.0
// Companion to the PARSIMONIA desktop program: shows, read-only, the status and usage page
// that the computer serves on the local network.
import SwiftUI
import WebKit

@main
struct ParsimoniaApp: App {
    @AppStorage("url") private var saved = ""
    @State private var pending = ""
    @State private var asking = false

    var body: some Scene {
        WindowGroup {
            ContentView(saved: $saved)
                .onOpenURL { link in
                    guard let address = Pairing.address(fromLink: link), address != saved else { return }
                    // A link may set the first address silently; replacing a saved one needs consent.
                    if Pairing.isValid(saved) {
                        pending = address
                        asking = true
                    } else {
                        saved = address
                    }
                }
                .alert("Înlocuiești calculatorul asociat?", isPresented: $asking) {
                    Button("Înlocuiește", role: .destructive) { saved = pending }
                    Button("Păstrează", role: .cancel) {}
                } message: {
                    Text("Un link cere conectarea aplicației la alt calculator. Acceptă doar dacă tocmai ai scanat codul de pe calculatorul tău.")
                }
        }
    }
}

/// Only plain-HTTP addresses of a private network, carrying a pairing code, are accepted.
enum Pairing {
    static func address(fromLink link: URL) -> String? {
        guard link.scheme == "parsimonia",
              let items = URLComponents(url: link, resolvingAgainstBaseURL: false)?.queryItems,
              let address = items.first(where: { $0.name == "u" })?.value,
              isValid(address)
        else { return nil }
        return address
    }

    static func isValid(_ text: String) -> Bool {
        guard let parts = URLComponents(string: text.trimmingCharacters(in: .whitespacesAndNewlines)),
              parts.scheme == "http",
              let host = parts.host,
              let token = parts.queryItems?.first(where: { $0.name == "t" })?.value
        else { return false }
        return token.count == 32 && token.allSatisfy { $0.isHexDigit } && isPrivate(host)
    }

    static func isPrivate(_ host: String) -> Bool {
        let fields = host.split(separator: ".", omittingEmptySubsequences: false)
        let numbers = fields.compactMap { Int($0) }
        guard fields.count == 4, numbers.count == 4, numbers.allSatisfy({ (0...255).contains($0) }) else { return false }
        switch (numbers[0], numbers[1]) {
        case (10, _), (192, 168), (169, 254), (172, 16...31), (100, 64...127):
            return true
        default:
            return false
        }
    }
}

struct ContentView: View {
    @Binding var saved: String
    @State private var typed = ""
    @State private var rejected = false
    @State private var failed = false
    @State private var reloads = 0

    var body: some View {
        if Pairing.isValid(saved) {
            connected
        } else {
            setup
        }
    }

    private var setup: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 16) {
                Text("PARSIMONIA").font(.largeTitle.bold())
                Text("Vezi pe telefon starea și consumul Claude Code de pe calculatorul tău.")
                Text("1. Pornește PARSIMONIA pe calculator.\n2. Apasă „Arată codul pentru telefon”.\n3. Scanează codul cu camera telefonului.\n4. În pagina deschisă, apasă „Deschide în aplicație”.")
                Text("Sau scrie aici adresa afișată sub cod:")
                TextField("http://192.168…", text: $typed)
                    .textFieldStyle(.roundedBorder)
                    .keyboardType(.URL)
                    .textInputAutocapitalization(.never)
                    .autocorrectionDisabled()
                Button("Conectează") {
                    let address = typed.trimmingCharacters(in: .whitespacesAndNewlines)
                    if Pairing.isValid(address) {
                        rejected = false
                        failed = false
                        saved = address
                    } else {
                        rejected = true
                    }
                }
                .buttonStyle(.borderedProminent)
                if rejected {
                    Text("Adresa nu este cea afișată de PARSIMONIA pe calculator. Copiaz-o întocmai, cu tot cu partea de după „?t=”.")
                        .foregroundColor(.red)
                }
            }
            .padding(24)
            .frame(maxWidth: .infinity, alignment: .leading)
        }
    }

    private var connected: some View {
        VStack(spacing: 0) {
            ZStack {
                WebView(address: saved, reloads: reloads, failed: $failed)
                if failed {
                    VStack(alignment: .leading, spacing: 12) {
                        Text("Calculatorul nu răspunde.").font(.title3.bold())
                        Text("Pornește PARSIMONIA pe calculator, apasă „Arată codul pentru telefon” și verifică dacă telefonul este în aceeași rețea Wi-Fi. Apoi apasă „Reîncarcă”. Dacă tot nu merge, apasă „Deconectează” și scanează din nou codul.")
                    }
                    .padding(24)
                    .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)
                    .background(Color(.systemBackground))
                }
            }
            Divider()
            HStack {
                Button("Reîncarcă") {
                    failed = false
                    reloads += 1
                }
                Spacer()
                Button("Deconectează", role: .destructive) {
                    failed = false
                    saved = ""
                }
            }
            .padding(.horizontal, 24)
            .padding(.vertical, 12)
        }
    }
}

struct WebView: UIViewRepresentable {
    let address: String
    let reloads: Int
    @Binding var failed: Bool

    func makeCoordinator() -> Coordinator {
        Coordinator(self)
    }

    func makeUIView(context: Context) -> WKWebView {
        let configuration = WKWebViewConfiguration()
        configuration.applicationNameForUserAgent = "PARSIMONIA-App"
        let view = WKWebView(frame: .zero, configuration: configuration)
        view.navigationDelegate = context.coordinator
        context.coordinator.load(view)
        return view
    }

    func updateUIView(_ view: WKWebView, context: Context) {
        context.coordinator.parent = self
        context.coordinator.load(view)
    }

    final class Coordinator: NSObject, WKNavigationDelegate {
        var parent: WebView
        private var shownAddress = ""
        private var shownReloads = -1

        init(_ parent: WebView) {
            self.parent = parent
        }

        func load(_ view: WKWebView) {
            guard shownAddress != parent.address || shownReloads != parent.reloads else { return }
            shownAddress = parent.address
            shownReloads = parent.reloads
            if let url = URL(string: parent.address) {
                view.load(URLRequest(url: url, cachePolicy: .reloadIgnoringLocalCacheData, timeoutInterval: 10))
            }
        }

        // Never leave the paired computer's page.
        func webView(_ webView: WKWebView, decidePolicyFor navigationAction: WKNavigationAction,
                     decisionHandler: @escaping (WKNavigationActionPolicy) -> Void) {
            let base = URL(string: parent.address)
            let next = navigationAction.request.url
            let same = next?.scheme == "http" && next?.host == base?.host && next?.port == base?.port
            decisionHandler(same ? .allow : .cancel)
        }

        func webView(_ webView: WKWebView, decidePolicyFor navigationResponse: WKNavigationResponse,
                     decisionHandler: @escaping (WKNavigationResponsePolicy) -> Void) {
            if navigationResponse.isForMainFrame,
               let http = navigationResponse.response as? HTTPURLResponse, http.statusCode >= 400 {
                fail()
            }
            decisionHandler(.allow)
        }

        func webView(_ webView: WKWebView, didFailProvisionalNavigation navigation: WKNavigation!, withError error: Error) {
            fail()
        }

        func webView(_ webView: WKWebView, didFail navigation: WKNavigation!, withError error: Error) {
            fail()
        }

        private func fail() {
            DispatchQueue.main.async {
                self.parent.failed = true
            }
        }
    }
}
