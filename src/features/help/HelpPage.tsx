import type { Locale } from '../../lib/i18n';
import { translate } from '../../lib/i18n';

type Props = { locale: Locale };

export function HelpPage({ locale }: Props) {
  const t = (k: Parameters<typeof translate>[1]) => translate(locale, k);
  return (
    <div className="page">
      <header className="page__header">
        <div>
          <p className="eyebrow">{t('app.name')}</p>
          <h1>{t('help.title')}</h1>
          <p className="page__lede">{t('help.subtitle')}</p>
        </div>
      </header>

      <section className="card">
        <div className="card__header">
          <div>
            <p className="eyebrow">{t('help.quickEyebrow')}</p>
            <h2 className="card__title">{t('help.quickTitle')}</h2>
            <p className="section-note">{t('help.quickNote')}</p>
          </div>
        </div>
        <div className="settings-grid">
          <div>
            <p className="field-label">{t('help.backupTitle')}</p>
            <p className="field-value">{t('help.backupBody')}</p>
          </div>
          <div>
            <p className="field-label">{t('help.restoreTitle')}</p>
            <p className="field-value">{t('help.restoreBody')}</p>
          </div>
          <div>
            <p className="field-label">{t('help.licenseTitle')}</p>
            <p className="field-value">{t('help.licenseBody')}</p>
          </div>
          <div>
            <p className="field-label">{t('help.reissueTitle')}</p>
            <p className="field-value">{t('help.reissueBody')}</p>
          </div>
          <div>
            <p className="field-label">{t('help.whatsappTitle')}</p>
            <p className="field-value">{t('help.whatsappBody')}</p>
          </div>
          <div>
            <p className="field-label">{t('help.demoTitle')}</p>
            <p className="field-value">{t('help.demoBody')}</p>
          </div>
          <div className="settings-grid__full">
            <p className="field-label">{t('help.supportTitle')}</p>
            <p className="field-value">{t('help.supportBody')}</p>
          </div>
        </div>
      </section>

      <section className="card">
        <div className="card__header">
          <div>
            <p className="eyebrow">{t('help.safetyEyebrow')}</p>
            <h2 className="card__title">{t('help.safetyTitle')}</h2>
          </div>
        </div>
        <ul className="compact-list">
          <li>{t('help.safety1')}</li>
          <li>{t('help.safety2')}</li>
          <li>{t('help.safety3')}</li>
          <li>{t('help.safety4')}</li>
        </ul>
      </section>
    </div>
  );
}
