/** Validates outside AI requests against privacy settings before handing them to the transport. */

import { validateExternalAiRequest } from "./requestValidation";
import {
  DEFAULT_EXTERNAL_AI_SETTINGS,
  ExternalAiGatewayError,
  type ExternalAiGateway,
  type ExternalAiRequest,
  type ExternalAiResponse,
  type ExternalAiSettings,
  type ExternalAiTransport,
  type PreparedExternalAiRequest,
} from "../externalAiTypes";

export function createExternalAiGateway(
  settings: ExternalAiSettings = DEFAULT_EXTERNAL_AI_SETTINGS,
  transport?: ExternalAiTransport,
): ExternalAiGateway {
  return {
    async send(request: ExternalAiRequest): Promise<ExternalAiResponse> {
      const provider = settings.provider;
      const outgoingPayload = validateExternalAiRequest(
        settings,
        provider,
        request,
        transport,
      );
      if (provider === "none") {
        throw new ExternalAiGatewayError(
          "provider_not_selected",
          "Choose the outside AI service before sending anything.",
        );
      }
      if (!transport) {
        throw new ExternalAiGatewayError(
          "transport_missing",
          "Outside AI sending is not set up.",
        );
      }

      const preparedRequest: PreparedExternalAiRequest = {
        feature: request.feature,
        sourceJobId: request.sourceJobId,
        provider,
        labels: request.labels,
        dataCategories: request.dataCategories,
        payload: outgoingPayload,
        previewShown: request.previewShown,
        userApproved: request.userApproved,
        explicitlyIncludedSensitiveData:
          request.explicitlyIncludedSensitiveData,
      };

      return transport.send(preparedRequest);
    },
  };
}
