// In-app confirmation dialog. Added by GarlicTransfer Enhanced.
//
// Upstream asked the main process for a native Windows message box, which
// ignores the skin and shows "GarlicTransfer Enhanced" in a grey system
// window. This dialog uses the same .modal styles as the rest of the app, so
// every skin and language applies to it.
(function (root, build) {
  const api = build(root);
  if (typeof module === 'object' && module.exports) module.exports = api;
  else root.GarlicDialog = api;
})(typeof window === 'object' ? window : globalThis, function build(root) {
  const translate = source => (root.GarlicI18n?.t ? root.GarlicI18n.t(source) : source);
  let queue = Promise.resolve();

  // Function = Build Dialog
  function create(document, { title, message, detail, confirmLabel, cancelLabel, danger }) {
    const dialog = document.createElement('dialog');
    dialog.className = 'modal app-dialog';
    dialog.setAttribute('aria-labelledby', 'appDialogTitle');
    dialog.setAttribute('aria-describedby', 'appDialogMessage');
    const heading = document.createElement('h2');
    heading.id = 'appDialogTitle';
    heading.textContent = title || translate('Please confirm');
    const text = document.createElement('p');
    text.id = 'appDialogMessage';
    text.className = 'app-dialog-message';
    text.textContent = message;
    dialog.append(heading, text);
    if (detail) {
      const hint = document.createElement('p');
      hint.className = 'modal-hint';
      hint.textContent = detail;
      dialog.append(hint);
    }
    const actions = document.createElement('div');
    actions.className = 'modal-actions app-dialog-actions';
    const cancel = document.createElement('button');
    cancel.type = 'button';
    cancel.value = 'cancel';
    cancel.textContent = cancelLabel || translate('Cancel');
    const confirm = document.createElement('button');
    confirm.type = 'button';
    confirm.value = 'confirm';
    confirm.className = danger ? 'btn-danger' : 'btn-primary';
    confirm.textContent = confirmLabel || translate('Continue');
    actions.append(cancel, confirm);
    dialog.append(actions);
    return { dialog, cancel, confirm };
  }

  // Function = Confirm
  // Resolves true when the person clicks the confirm button. Escape, the
  // cancel button and closing the window resolve false. Dialogs open one at a
  // time, in the order they were asked for.
  function confirm(message, options = {}) {
    const document = options.document || root.document;
    const run = () => new Promise(resolve => {
      if (!document?.body || typeof document.createElement('dialog').showModal !== 'function') {
        resolve(false);
        return;
      }
      const { dialog, cancel, confirm: accept } = create(document, { ...options, message: String(message ?? '') });
      let settled = false;
      const finish = value => {
        if (settled) return;
        settled = true;
        if (dialog.open) dialog.close();
        dialog.remove();
        resolve(value);
      };
      cancel.addEventListener('click', () => finish(false));
      accept.addEventListener('click', () => finish(true));
      dialog.addEventListener('cancel', event => { event.preventDefault(); finish(false); });
      dialog.addEventListener('close', () => finish(false));
      document.body.append(dialog);
      dialog.showModal();
      // Cancel has focus, like the native dialog it replaces.
      cancel.focus();
    });
    const result = queue.then(run, run);
    queue = result.catch(() => {});
    return result;
  }

  // Function = Choose
  // Several answers: choices = [{ value, label, primary, danger }]. Resolves
  // the value of the button clicked, or null for Cancel, Escape or closing.
  function choose(message, options = {}) {
    const document = options.document || root.document;
    const choices = Array.isArray(options.choices) ? options.choices : [];
    const run = () => new Promise(resolve => {
      if (!document?.body || typeof document.createElement('dialog').showModal !== 'function') {
        resolve(null);
        return;
      }
      const { dialog, cancel, confirm: placeholder } = create(document, { ...options, message: String(message ?? '') });
      dialog.classList.add('app-dialog-choices');
      let settled = false;
      const finish = value => {
        if (settled) return;
        settled = true;
        if (dialog.open) dialog.close();
        dialog.remove();
        resolve(value);
      };
      const buttons = choices.map(choice => {
        const button = document.createElement('button');
        button.type = 'button';
        button.value = String(choice.value);
        button.className = choice.danger ? 'btn-danger' : choice.primary ? 'btn-primary' : '';
        button.textContent = choice.label;
        button.addEventListener('click', () => finish(choice.value));
        return button;
      });
      placeholder.replaceWith(...buttons);
      cancel.parentElement.append(cancel);
      cancel.addEventListener('click', () => finish(null));
      dialog.addEventListener('cancel', event => { event.preventDefault(); finish(null); });
      dialog.addEventListener('close', () => finish(null));
      document.body.append(dialog);
      dialog.showModal();
      (buttons.find(button => button.classList.contains('btn-primary')) || cancel).focus();
    });
    const result = queue.then(run, run);
    queue = result.catch(() => {});
    return result;
  }

  // Function = Supported
  // True in the app. Elsewhere (the jsdom tests, which answer the native
  // confirmation themselves) callers keep window.saveTransfer.confirm.
  function supported(document = root.document) {
    const agent = document?.defaultView?.navigator?.userAgent || '';
    return /\bElectron\//.test(agent) && Boolean(document.body) && typeof document.createElement('dialog').showModal === 'function';
  }

  return { confirm, choose, supported };
});
